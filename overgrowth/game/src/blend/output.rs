// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Pose ownership. Blend trees build temporary samples, the rig keeps the
//! last sample, and timeline restore can replace the IK sequence separately.
//! Empty strings and map headers point into themselves, so a sample must
//! always be constructed in its final storage.
use crate::{Ptr, text, view};
use std::ptr;
use view::{
    owners,
    records::WORD,
    tree::{
        lookup::Key,
        mutation::{self, Ops as Tree},
    },
    vector::Ops,
};

pub(crate) unsafe extern "C" fn bone(dst: Ptr) {
    unsafe {
        dst.cast::<[f32; 7]>().write([0., 0., 0., 1., 0., 0., 0.]);
    }
}
pub(crate) unsafe extern "C" fn weapon_bones(dst: Ptr) {
    for i in 0..4 {
        unsafe {
            bone(dst.add(28 * i));
        }
    }
}
pub(crate) unsafe extern "C" fn weapon(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 12);
        bone(dst.add(12));
        dst.add(40)
            .cast::<[f32; 16]>()
            .write(std::array::from_fn(|i| if i % 5 == 0 { 1. } else { 0. }));
    }
}
pub(crate) unsafe fn copy_weapon(dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy(src, dst, 104);
    }
}
pub(crate) unsafe fn assign_weapon(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        copy_weapon(dst, src);
    }
    dst
}

// A blended bone path owns a vector of bone indices and a label. The two
// transforms and weight that follow have no pointers. Four bytes of final
// alignment padding are never read as pose data.
const PATH_NAME: usize = 24;
const WEIGHT: usize = 56;
const LABEL: usize = 8;
unsafe extern "C" fn new_path(dst: Ptr) {
    unsafe {
        owners::vector(dst);
        text::empty(dst.add(PATH_NAME));
        dst.add(WEIGHT).cast::<f32>().write(0.);
        bone(dst.add(60));
        bone(dst.add(88));
    }
}
unsafe extern "C" fn release_path(item: Ptr) {
    unsafe {
        text::destroy(item.add(PATH_NAME));
        WORD.free(item);
    }
}
unsafe extern "C" fn new_key(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, LABEL);
        text::empty(dst.add(LABEL));
    }
}
unsafe extern "C" fn release_key(item: Ptr) {
    unsafe {
        text::destroy(item.add(LABEL));
    }
}

macro_rules! fields {
    ($path:ident,$key:ident,$words:expr,$string:path) => {
        unsafe extern "C" fn $path(dst: Ptr, src: Ptr) {
            unsafe {
                $words(dst, src);
                $string(dst.add(PATH_NAME), src.add(PATH_NAME));
                ptr::copy(src.add(WEIGHT), dst.add(WEIGHT), 60);
            }
        }
        unsafe extern "C" fn $key(dst: Ptr, src: Ptr) {
            unsafe {
                ptr::copy(src, dst, LABEL);
                $string(dst.add(LABEL), src.add(LABEL));
            }
        }
    };
}
fields!(copy_path, copy_key, |a, b| WORD.init_copy(a, b), text::copy);
fields!(take_path, take_key, owners::take, text::move_to);
fields!(
    write_path,
    write_key,
    |a, b| WORD.assign(a, b),
    text::assign
);
fields!(
    swap_path,
    swap_key,
    |a, b| WORD.assign_move(a, b),
    text::replace
);
pub(crate) unsafe fn assign_path(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        write_path(dst, src);
    }
    dst
}
pub(crate) unsafe fn assign_key(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        write_key(dst, src);
    }
    dst
}

pub(crate) const PATHS: Ops = Ops::owned(120, new_path, release_path, copy_path, take_path)
    .assignments(write_path, swap_path);
pub(crate) const KEYS: Ops =
    Ops::owned(40, new_key, release_key, copy_key, take_key).assignments(write_key, swap_key);
pub(crate) const BONES: Ops = Ops::initialized(28, bone);

// The compiler checks all four map specializations. A node allocation
// includes tree links, key and mapped value, with alignment rounded up.
unsafe extern "C" fn new_named_path(dst: Ptr, name: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, name);
        new_path(dst.add(32));
    }
}
unsafe extern "C" fn drop_named_path(dst: Ptr) {
    unsafe {
        release_path(dst.add(32));
        text::destroy(dst);
    }
}
unsafe extern "C" fn new_named_key(dst: Ptr, name: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, name);
        new_key(dst.add(32));
    }
}
unsafe extern "C" fn drop_named_key(dst: Ptr) {
    unsafe {
        release_key(dst.add(32));
        text::destroy(dst);
    }
}
unsafe extern "C" fn new_attachment(dst: Ptr, id: Ptr, _: Ptr) {
    unsafe {
        dst.cast::<i32>().write(id.cast::<i32>().read());
        weapon(dst.add(4));
    }
}
unsafe extern "C" fn copy_attachment(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        ptr::copy_nonoverlapping(entry, dst, 108);
    }
}
unsafe extern "C" fn no_drop(_: Ptr) {}
const NAMES: Tree = Tree::owned(184, 32, new_named_path, drop_named_path);
const LABELS: Tree = Tree::owned(104, 32, new_named_key, drop_named_key);
const WEAPONS: Tree = Tree::owned(144, 4, new_attachment, no_drop);
const COPY_WEAPONS: Tree = Tree::owned(144, 4, copy_attachment, no_drop);
pub(crate) unsafe fn path_at(tree: Ptr, name: Ptr) -> Ptr {
    unsafe { NAMES.access(Key::Text, tree, name) }
}
pub(crate) unsafe extern "C" fn drop_paths(tree: Ptr) {
    unsafe {
        NAMES.free(tree);
    }
}
pub(crate) unsafe fn key_at(tree: Ptr, name: Ptr) -> Ptr {
    unsafe { LABELS.access(Key::Text, tree, name) }
}
pub(crate) unsafe extern "C" fn drop_keys(tree: Ptr) {
    unsafe {
        LABELS.free(tree);
    }
}
pub(crate) unsafe fn weapon_at(tree: Ptr, key: Ptr) -> Ptr {
    unsafe { WEAPONS.access(Key::Signed, tree, key) }
}
pub(crate) unsafe fn clear_weapons(tree: Ptr) {
    unsafe {
        WEAPONS.clear(tree);
    }
}
pub(crate) unsafe fn assign_weapons(tree: Ptr, src: Ptr) -> Ptr {
    unsafe { COPY_WEAPONS.copy_assign(tree, src) }
}

const OLD: usize = 240;
const CENTER: usize = 272;
const MAP: usize = 288;
const RAW: usize = 336;
const DELTA: usize = 360;
// weapon and body transforms, four per-weapon channels, physics,
// IK, morph targets and status curves, in asset declaration order.
const CHANNELS: [Ops; 10] = [
    BONES, WORD, WORD, WORD, WORD, BONES, WORD, PATHS, KEYS, KEYS,
];

pub(crate) unsafe extern "C" fn destroy(dst: Ptr) {
    unsafe {
        BONES.free(dst.add(RAW));
        WEAPONS.free(dst.add(MAP));
        text::destroy(dst.add(OLD));
        for (i, ops) in CHANNELS.iter().enumerate().rev() {
            ops.free(dst.add(i * 24));
        }
    }
}
pub(crate) unsafe fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        for (i, ops) in CHANNELS.iter().enumerate() {
            ops.init_copy(dst.add(i * 24), src.add(i * 24));
        }
        text::copy(dst.add(OLD), src.add(OLD));
        ptr::copy_nonoverlapping(src.add(CENTER), dst.add(CENTER), 16);
        COPY_WEAPONS.copy_init(dst.add(MAP), src.add(MAP));
        BONES.init_copy(dst.add(RAW), src.add(RAW));
        ptr::copy_nonoverlapping(src.add(DELTA), dst.add(DELTA), 16);
    }
}
pub(crate) unsafe fn take(dst: Ptr, src: Ptr) {
    unsafe {
        for i in 0..CHANNELS.len() {
            owners::take(dst.add(i * 24), src.add(i * 24));
        }
        text::move_to(dst.add(OLD), src.add(OLD));
        ptr::copy_nonoverlapping(src.add(CENTER), dst.add(CENTER), 16);
        mutation::move_init(dst.add(MAP), src.add(MAP));
        owners::take(dst.add(RAW), src.add(RAW));
        ptr::copy_nonoverlapping(src.add(DELTA), dst.add(DELTA), 16);
    }
}
pub(crate) unsafe fn replace(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        if dst != src {
            for (i, ops) in CHANNELS.iter().enumerate() {
                ops.assign_move(dst.add(i * 24), src.add(i * 24));
            }
            text::replace(dst.add(OLD), src.add(OLD));
            ptr::copy_nonoverlapping(src.add(CENTER), dst.add(CENTER), 16);
            WEAPONS.free(dst.add(MAP));
            mutation::move_init(dst.add(MAP), src.add(MAP));
            BONES.assign_move(dst.add(RAW), src.add(RAW));
            ptr::copy_nonoverlapping(src.add(DELTA), dst.add(DELTA), 16);
        }
        dst
    }
}

#[cfg(test)]
#[path = "output_test.rs"]
mod tests;
