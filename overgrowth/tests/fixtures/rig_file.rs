// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Adapter for the native skeleton-reader comparison.
use crate::movement::Vec3;
use crate::rig_file::{Binding, Error, Joint, decode};
use std::ffi::c_void;
type Matrix = [f32; 16];
type Quad = [f32; 4];
#[repr(C)]
struct Span<T> {
    ptr: *const T,
    len: usize,
}
impl<T> Span<T> {
    fn from(s: &[T]) -> Self {
        Self {
            ptr: s.as_ptr(),
            len: s.len(),
        }
    }
    fn get(&self) -> &[T] {
        // ABI input spans point into immutable Model/Asset vectors.
        unsafe { crate::mesh::input(self.ptr, self.len) }
    }
}
#[repr(C)]
pub struct Source {
    vertices: Span<Vec3>,
    collapse: Span<i32>,
    optimize: Span<i32>,
    mass: Span<f32>,
    original: i32,
}
#[repr(C)]
struct Chain {
    name: Span<u8>,
    bone: i32,
    length: i32,
}
#[repr(C)]
pub struct RigView {
    points: Span<Vec3>,
    ends: Span<i32>,
    hierarchy: Span<i32>,
    point_parents: Span<i32>,
    bone_parents: Span<i32>,
    mass: Span<f32>,
    centers: Span<Vec3>,
    matrices: Span<Matrix>,
    joints: Span<Joint>,
    chains: Span<Chain>,
    weights: Span<Quad>,
    ids: Span<Quad>,
    symmetry: Span<i32>,
    stage: i32,
}

/// # Safety
/// The caller holds the file, model, and optional mass reference alive for
/// this call. The callback copies all output before the local buffers drop.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_rig_decode(
    data: *const u8,
    n: usize,
    source: &Source,
    ctx: *mut c_void,
    publish: extern "C" fn(*mut c_void, &RigView, bool),
) -> i32 {
    let model = Binding {
        original: source.original,
        vertices: source.vertices.get(),
        collapse: source.collapse.get(),
        optimize: source.optimize.get(),
        mass: source.mass.get(),
    };
    let rig = match decode(unsafe { crate::mesh::input(data, n) }, &model) {
        Ok(rig) => rig,
        Err(e) => return e as i32,
    };
    let chains: Vec<_> = rig
        .chains
        .iter()
        .map(|&(name, bone, length)| Chain {
            name: Span::from(name),
            bone,
            length,
        })
        .collect();
    let view = RigView {
        points: Span::from(&rig.points),
        ends: Span::from(&rig.ends),
        hierarchy: Span::from(&rig.hierarchy),
        point_parents: Span::from(&rig.point_parents),
        bone_parents: Span::from(&rig.bone_parents),
        mass: Span::from(&rig.mass),
        centers: Span::from(&rig.centers),
        matrices: Span::from(&rig.matrices),
        joints: Span::from(&rig.joints),
        chains: Span::from(&chains),
        weights: Span::from(&rig.weights),
        ids: Span::from(&rig.ids),
        symmetry: Span::from(&rig.symmetry),
        stage: rig.stage,
    };
    let asymmetric = rig.symmetry.contains(&-1);
    publish(ctx, &view, asymmetric);
    if asymmetric {
        Error::Asymmetric as i32
    } else {
        0
    }
}
