// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Only for the native differential harness. Translate the legacy signatures
//! in native/{blend,retarget}.inc to the same borrowed rigs as the game.
use crate::blend::{
    PoseMut,
    retarget::{self, Rigs},
};
use crate::clip_control::View;
use crate::movement::{BoneTransform, Vec3};
use std::ffi::c_void;
use std::slice;
type Matrix = [f32; 16];
#[repr(C)]
pub struct Skeleton {
    bind: View<Matrix>,
    points: View<Vec3>,
    ends: View<[i32; 2]>,
    hierarchy: View<i32>,
    bone_parents: View<i32>,
    symmetry: View<i32>,
    center: Vec3,
    left_leg: i32,
    right_leg: i32,
    leg_depth: i32,
    torso: i32,
    tail: i32,
    tail_depth: i32,
}

impl Skeleton {
    fn borrow(&self) -> retarget::Skeleton<'_> {
        retarget::Skeleton {
            bind: self.bind.as_slice(),
            points: self.points.as_slice(),
            ends: self.ends.as_slice(),
            hierarchy: self.hierarchy.as_slice(),
            bone_parents: self.bone_parents.as_slice(),
            symmetry: self.symmetry.as_slice(),
            center: self.center,
            left_leg: self.left_leg,
            right_leg: self.right_leg,
            leg_depth: self.leg_depth,
            torso: self.torso,
            tail: self.tail,
            tail_depth: self.tail_depth,
        }
    }
}
#[repr(C)]
pub struct Output {
    bones: *mut BoneTransform,
    bone_count: usize,
    physics: *mut f32,
    joint_count: usize,
}

impl Output {
    fn slices(&mut self) -> (&mut [BoneTransform], &mut [f32]) {
        // SAFETY: C++ allocates and initializes two disjoint vectors, both
        // distinct from all input views. Do not form a slice from a null data().
        unsafe {
            let bones = if self.bone_count == 0 {
                &mut [][..]
            } else {
                slice::from_raw_parts_mut(self.bones, self.bone_count)
            };
            let physics = if self.joint_count == 0 {
                &mut [][..]
            } else {
                slice::from_raw_parts_mut(self.physics, self.joint_count)
            };
            (bones, physics)
        }
    }
}

#[repr(C)]
pub struct Ik {
    transform: *mut BoneTransform,
    path: *mut i32,
    count: usize,
    left: bool,
    right: bool,
}
#[repr(C)]
pub struct Tracks {
    items: *mut BoneTransform,
    item_count: usize,
    relative: *mut i32,
    relative_count: usize,
    ik: *mut c_void,
    ik_count: usize,
    path: extern "C" fn(*mut c_void, usize) -> Ik,
}

unsafe fn mutable<'a, T>(ptr: *mut T, n: usize) -> &'a mut [T] {
    if n == 0 {
        &mut []
    } else {
        unsafe { slice::from_raw_parts_mut(ptr, n) }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_rig_mirror(bone: &mut BoneTransform, xy: bool) {
    retarget::mirror_transform(bone, xy);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_retarget(
    source: &Skeleton,
    target: &Skeleton,
    mirror: Option<&Skeleton>,
    same: bool,
    parents: &View<i32>,
    output: &mut Output,
    center: &mut Vec3,
    tracks: &Tracks,
) {
    let (bones, physics) = output.slices();
    let rigs = (
        source.borrow(),
        target.borrow(),
        mirror.map(Skeleton::borrow),
    );
    let ik = (0..tracks.ik_count).map(|i| unsafe {
        let item = (tracks.path)(tracks.ik, i);
        retarget::Ik {
            transform: &mut *item.transform,
            path: mutable(item.path, item.count),
            left: item.left,
            right: item.right,
        }
    });
    retarget::apply(
        Rigs {
            source: &rigs.0,
            target: &rigs.1,
            mirror: rigs.2.as_ref(),
            same,
        },
        parents.as_slice(),
        PoseMut { bones, physics },
        center,
        retarget::Tracks {
            items: unsafe { mutable(tracks.items, tracks.item_count) },
            relative: unsafe { mutable(tracks.relative, tracks.relative_count) },
            ik,
        },
    );
}
