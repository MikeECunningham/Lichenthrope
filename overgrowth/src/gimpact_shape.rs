/*
This source file is part of GIMPACT Library.

For the latest info, see http://gimpact.sourceforge.net/

Copyright (c) 2007 Francisco Leon Najera. C.C. 80087371.
email: projectileman@yahoo.com


This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered Rust port of btGImpactShape.cpp and btGImpactMassUtil.h.
//! The mesh owns the strided vertex buffers and their lock. Callbacks only
//! borrow a child, vertex or query result during the synchronous visit.
use super::mesh_bvh::{MeshBuffer, decode, vertex};
use super::shapes::{Transform, Vector, add, scale, vector};
use crate::collision::{dot, sub};
use std::{array::from_fn, ffi::c_void};

type V = [f32; 3];
type Shape = *const c_void;
type Read = extern "C" fn(Shape, i32, f32, &mut V) -> *const Transform;

// Keep the native manager unlocked during the actual lock callback and
// locked through the unlock callback. The two thread configurations differ
// only in the lifetime of the outermost lock.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gim_lock(
    count: *mut i32,
    enter: bool,
    manager: *mut c_void,
    change: extern "C" fn(*mut c_void, bool),
) {
    let depth = unsafe { count.read() };
    if enter {
        if depth == 0 {
            change(manager, true);
        }
        unsafe {
            count.write(depth.saturating_add(1));
        }
    } else if depth > 0 {
        if depth == 1 {
            change(manager, false);
        }
        unsafe {
            count.write(depth - 1);
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gim_report(
    mesh: &MeshBuffer,
    ids: *const i32,
    count: i32,
    part: i32,
    ctx: *mut c_void,
    submit: extern "C" fn(*mut c_void, *mut Vector, i32, i32),
) {
    for i in (0..count).rev() {
        let id = unsafe { ids.add(i as usize).read() };
        if let Some(vertices) = unsafe { decode(mesh, id, true) } {
            let mut triangle = vertices.map(vector);
            submit(ctx, triangle.as_mut_ptr(), part, id);
        }
    }
}

fn point_mass(count: i32, mass: f32, mut read: impl FnMut(i32) -> V) -> V {
    let mut sum = [0.; 3];
    if count > 0 {
        let share = mass / count as f32;
        for i in (0..count).rev() {
            sum = add(sum, scale(squared_radii(read(i)), share));
        }
    }
    sum
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gim_point_mass(mesh: &MeshBuffer, mass: f32, out: &mut V) {
    *out = point_mass(mesh.vertex_count, mass, |i| {
        unsafe { vertex(mesh, i, true) }.unwrap_or([0.; 3])
    });
}

fn squared_radii([x, y, z]: V) -> V {
    [y * y + z * z, x * x + z * z, x * x + y * y]
}

fn transformed(inertia: V, pose: &Transform) -> V {
    // GImpact multiplies each rotated diagonal by its perpendicular
    // squared distance. This differs from btCompoundShape's axis solver.
    let arms = squared_radii(pose.origin.0);
    from_fn(|i| {
        let row = pose.rows[i].0;
        dot(from_fn(|j| row[j] * inertia[j]), row) * arms[i]
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gim_inertia(
    shape: Shape,
    count: i32,
    mass: f32,
    read: Read,
    out: &mut V,
) {
    let mut sum = [0.; 3];
    if count > 0 {
        let share = mass / count as f32;
        for i in (0..count).rev() {
            let mut value = [0.; 3];
            let pose = read(shape, i, share, &mut value);
            let contribution = if pose.is_null() {
                value
            } else {
                transformed(value, unsafe { &*pose })
            };
            sum = add(sum, contribution);
        }
    }
    *out = sum;
}

#[unsafe(no_mangle)]
extern "C" fn lich_gim_direction(start: &Vector, end: &Vector, out: &mut Vector) {
    let direction = sub(end.0, start.0);
    *out = vector(scale(direction, 1. / dot(direction, direction).sqrt()));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gim_visit(
    ctx: *mut c_void,
    indices: *const i32,
    count: i32,
    emit: extern "C" fn(*mut c_void, i32),
) {
    // Multipart meshes walk parts in reverse. Within each part Bullet also
    // delivers hits in reverse query order, independently of triangle ID.
    for index in (0..count).rev() {
        let id = if indices.is_null() {
            index
        } else {
            unsafe { *indices.add(index as usize) }
        };
        emit(ctx, id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_locks_acquire_once_and_release_after_last_user() {
        extern "C" fn event(ctx: *mut c_void, acquire: bool) {
            unsafe { (*ctx.cast::<Vec<bool>>()).push(acquire) };
        }
        let mut events = Vec::<bool>::new();
        let mut count = 0;
        for enter in [false, true, true, false, true, false, false, false] {
            unsafe { lich_gim_lock(&mut count, enter, (&raw mut events).cast(), event) };
        }
        assert_eq!(events, [true, false]);
        assert_eq!(count, 0);
    }

    #[test]
    fn rotated_mass_uses_gimpact_arms() {
        let t = Transform {
            rows: [[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]].map(vector),
            origin: vector([1., 2., 3.]),
        };
        assert_eq!(transformed([2., 4., 6.], &t), [52., 20., 30.]);
    }

    #[test]
    fn point_mass_is_split_before_accumulation() {
        let sum = point_mass(2, 6., |i| [[1., 2., 0.], [3., 0., 0.]][i as usize]);
        assert_eq!(sum, [12., 30., 42.]);
    }

    #[test]
    fn mesh_and_part_enumeration_are_both_reversed() {
        extern "C" fn append(ctx: *mut c_void, id: i32) {
            unsafe { (*ctx.cast::<Vec<i32>>()).push(id) }
        }
        let mut visited: Vec<i32> = vec![];
        let ctx = std::ptr::from_mut(&mut visited).cast();
        unsafe {
            lich_gim_visit(ctx, std::ptr::null(), 2, append);
            lich_gim_visit(ctx, [7, 9, 2].as_ptr(), 3, append);
        }
        assert_eq!(visited, [1, 0, 2, 9, 7]);
    }
}
#[path = "gimpact_shape_api.rs"]
pub(super) mod api;
