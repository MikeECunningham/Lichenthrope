/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
//! Altered serial and batched contact setup from Bullet 2.89. A serial
//! solver grows each pool as contacts arrive. A parallel solver receives
//! disjoint ranges allocated ahead of time by the manifold prefix pass.

use super::*;

#[repr(C, align(8))]
pub(super) struct Point {
    pub(super) local: MaybeUninit<[u8; 32]>,
    pub(super) world_b: Vector,
    pub(super) world_a: Vector,
    pub(super) normal: Vector,
    pub(super) distance: f32,
    pub(super) friction: f32,
    pub(super) rolling: f32,
    pub(super) spinning: f32,
    pub(super) restitution: f32,
    pub(super) identifiers: MaybeUninit<[u8; 28]>,
    pub(super) flags: i32,
    pub(super) previous: f32,
    pub(super) history: MaybeUninit<[u8; 12]>,
    pub(super) motion: [f32; 2],
    pub(super) cfm: f32,
    pub(super) erp: f32,
    pub(super) slip: f32,
    pub(super) age: MaybeUninit<i32>,
    pub(super) tangent: [MaybeUninit<Vector>; 2],
}
#[repr(C)]
pub(super) struct Setup<'a> {
    pub(super) ends: [Endpoint<'a>; 2],
    pub(super) slide: [Surface<'a>; 2],
    pub(super) roll: [Surface<'a>; 2],
    pub(super) origin: [&'a V; 2],
    pub(super) settings: Settings,
    pub(super) ids: [i32; 2],
    pub(super) mode: i32,
    pub(super) friction_erp: f32,
}

const _: () = {
    assert!(size_of::<Point>() == 208);
    assert!(std::mem::offset_of!(Point, tangent) == 172);
    assert!(size_of::<Setup>() == 232);
};

type Append = extern "C" fn(*mut c_void, i32, i32, &mut i32) -> *mut Row;

enum Destination {
    Serial {
        ctx: *mut c_void,
        append: Append,
    },
    Parallel {
        index: i32,
        contact: *mut Row,
        friction: *mut Row,
        rolling: *mut Row,
    },
}

impl Destination {
    // The three pools relocate independently. Get a complete range in
    // a single allocation before writing any pointers into that pool.
    unsafe fn allocate(
        &self,
        mask: i32,
        directions: i32,
    ) -> (*mut Row, *mut Row, *mut Row, i32, i32) {
        match *self {
            Self::Serial { ctx, append } => {
                let (mut index, mut tangent) = (0, 0);
                let contact = append(ctx, 0, 1, &mut index);
                let friction = append(ctx, 1, directions, &mut tangent);
                let rolling = if mask < 0 {
                    ptr::null_mut()
                } else {
                    append(ctx, 2, 1 + mask.count_ones() as i32, &mut 0)
                };
                (contact, friction, rolling, index, tangent)
            }
            Self::Parallel {
                index,
                contact,
                friction,
                rolling,
            } => (contact, friction, rolling, index, unsafe {
                (*contact).friction_index
            }),
        }
    }
}

impl Setup<'_> {
    unsafe fn point(&self, point: *mut Point, target: Destination) {
        let cp = unsafe { &mut *point };
        let parallel = matches!(target, Destination::Parallel { .. });
        let ra = sub(cp.world_a.0, *self.origin[0]);
        let rb = sub(cp.world_b.0, *self.origin[1]);
        let mut axes = [Vector::default(); 2];
        let mask = if cp.rolling > 0. {
            unsafe {
                lich_impulse_rolling_axes(
                    &cp.normal.0,
                    &self.roll,
                    i32::from(parallel),
                    axes.as_mut_ptr(),
                )
            }
        } else {
            -1
        };
        let directions = if self.mode & TWO_TANGENTS != 0 { 2 } else { 1 };
        let (contact, slide, roll, index, tangent) = unsafe { target.allocate(mask, directions) };
        let input = Contact {
            distance: cp.distance,
            friction: cp.friction,
            restitution: cp.restitution,
            previous: cp.previous,
            cfm: cp.cfm,
            erp: cp.erp,
            flags: cp.flags,
        };
        // All rows are private to this contact. Shared fixed endpoints
        // are read-only even when warm starting is enabled.
        unsafe {
            (*contact).ids = self.ids;
            (*contact).source = point.cast();
            (*contact).friction_index = tangent;
            lich_impulse_contact(
                contact,
                &self.ends,
                &cp.normal.0,
                &ra,
                &rb,
                &input,
                &self.settings,
            );
        }
        let anchor = cp.flags & 16 != 0;
        let friction = |row: *mut Row,
                        axis: V,
                        torque: bool,
                        coefficient: f32,
                        desired: f32,
                        slip: f32| {
            unsafe {
                (*row).ids = self.ids;
                (*row).source = ptr::null_mut();
                (*row).friction_index = index;
                lich_impulse_friction(
                    row,
                    &self.ends,
                    &axis,
                    &ra,
                    &rb,
                    self.settings.relaxation,
                    desired,
                    slip,
                    coefficient,
                    anchor.then_some(&cp.world_a.0),
                    anchor.then_some(&cp.world_b.0),
                    self.friction_erp,
                    self.settings.dt,
                    i32::from(torque),
                );
            }
        };
        if mask >= 0 {
            friction(roll, cp.normal.0, true, cp.spinning, 0., 0.);
            let mut next = 1;
            for (i, axis) in axes.into_iter().enumerate() {
                let row = roll.wrapping_add(next);
                if mask & (1 << i) != 0 {
                    friction(row, axis.0, true, cp.rolling, 0., 0.);
                    next += 1;
                } else if parallel {
                    // Batched allocation always reserves all three rows.
                    // Suppress collapsed axes without shifting later rows.
                    unsafe { (*row).friction_index = -1 };
                    next += 1;
                }
            }
        }
        let tangents = cp.tangent.as_mut_ptr().cast::<Vector>();
        let cached = unsafe {
            lich_impulse_tangents(
                &*self.ends[0].body,
                &*self.ends[1].body,
                &ra,
                &rb,
                &cp.normal.0,
                &self.slide,
                self.mode,
                &mut cp.flags,
                tangents,
                tangents.add(1),
            )
        } != 0;
        for i in 0..directions as usize {
            // A cached tangent was initialized in a previous step. If
            // uncached, the current call computed every direction in use.
            let axis = unsafe { cp.tangent[i].assume_init() }.0;
            let (speed, slip) = if cached {
                (cp.motion[i], cp.slip)
            } else {
                (0., 0.)
            };
            friction(slide.wrapping_add(i), axis, false, cp.friction, speed, slip);
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_solver_manifold(
    setup: &Setup<'_>,
    points: *mut Point,
    count: i32,
    threshold: f32,
    ctx: *mut c_void,
    append: Append,
) {
    let fixed = setup.ends.iter().all(|end| {
        let mass = unsafe { (*end.body).inv_mass.0 };
        dot(mass, mass) < f32::EPSILON * f32::EPSILON
    });
    if fixed {
        return;
    }
    for i in 0..count.clamp(0, 4) as usize {
        let point = unsafe { points.add(i) };
        if unsafe { (*point).distance } <= threshold {
            unsafe { setup.point(point, Destination::Serial { ctx, append }) };
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_solver_batched_contact(
    setup: &Setup<'_>,
    index: i32,
    contact: *mut Row,
    friction: *mut Row,
    rolling: *mut Row,
) {
    unsafe {
        setup.point(
            (*contact).source.cast(),
            Destination::Parallel {
                index,
                contact,
                friction,
                rolling,
            },
        )
    };
}
