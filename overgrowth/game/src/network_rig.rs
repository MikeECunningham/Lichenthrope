// Source/Objects/riggedobject.cpp. Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
//! Convert owner poses to the receiver's joint frames and skinning matrices.
//! Joint traversal must match the owner even for disconnected limbs and
//! chains linked by a connector without a rigid body.

use crate::movement::affine::{point, product, translated};
use crate::movement::rotation::matrix_from_quaternion;
use crate::movement::rotation::{normalize, relative_rotation};
use crate::movement::{Quaternion, Vec3};
use crate::snapshot::{Bone, Link};
use crate::spline;

type Matrix = [f32; 16];
const IDENTITY: Matrix = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Bind {
    pub(crate) ends: [i32; 2],
    pub(crate) origin: Vec3,
    pub(crate) rotation: Matrix,
    pub(crate) present: bool,
}

impl Bind {
    fn joint(&self, p: Vec3) -> Vec3 {
        let delta = p - self.origin;
        let column = |i: usize| {
            Vec3(self.rotation[i], self.rotation[i + 1], self.rotation[i + 2]).dot(delta)
        };
        Vec3(column(0), column(4), column(8))
    }
}

pub(crate) fn build_links(
    bones: &[Bind],
    points: &[Vec3],
    scale: f32,
    links: &mut [Link],
    order: &mut [i32],
) {
    let mut attached = vec![Vec::new(); points.len()];
    for (id, bone) in bones.iter().enumerate() {
        links[id] = Link {
            parent: -1,
            joint_in_parent: Vec3::ZERO,
            joint_in_child: Vec3::ZERO,
        };
        if bone.present {
            for end in bone.ends {
                if let Some(children) = attached.get_mut(end as usize) {
                    children.push(id);
                }
            }
        }
    }
    let mut seen = vec![false; bones.len()];
    let mut tail = 0;
    for root in 0..bones.len() {
        if seen[root] {
            continue;
        }
        seen[root] = true;
        let mut head = tail;
        order[tail] = root as i32;
        tail += 1;
        while head < tail {
            let parent = order[head] as usize;
            head += 1;
            let start = &bones[parent];
            if !start.present {
                continue;
            }
            for end in start.ends {
                let through_connector = bones.iter().filter(|b| !b.present).filter_map(|b| {
                    if b.ends[0] == end {
                        Some(b.ends[1])
                    } else if b.ends[1] == end {
                        Some(b.ends[0])
                    } else {
                        None
                    }
                });
                for point in std::iter::once(end).chain(through_connector) {
                    let Some(children) = attached.get(point as usize) else {
                        continue;
                    };
                    let joint = points[point as usize] * scale;
                    for &child in children {
                        if seen[child] {
                            continue;
                        }
                        seen[child] = true;
                        links[child] = Link {
                            parent: parent as i32,
                            joint_in_parent: start.joint(joint),
                            joint_in_child: bones[child].joint(joint),
                        };
                        order[tail] = child as i32;
                        tail += 1;
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pose {
    scale: f32,
    rest: Vec3,
    position: Vec3,
    inverse: Quaternion,
    rotation: Quaternion,
    model: f32,
}

impl Pose {
    fn blend(self, b: Self, t: f32) -> Self {
        let l = 1. - t;
        Self {
            scale: l * self.scale + t * b.scale,
            rest: self.rest * l + b.rest * t,
            position: self.position * l + b.position * t,
            inverse: self.inverse.slerp(b.inverse, t),
            rotation: self.rotation.slerp(b.rotation, t),
            model: l * self.model + t * b.model,
        }
    }

    fn matrix(self) -> Matrix {
        let local = product(
            &matrix_from_quaternion(normalize(self.inverse)),
            &translated(IDENTITY, self.rest),
        );
        let mut scale = IDENTITY;
        scale[0] = self.scale * self.model;
        scale[5] = scale[0];
        scale[10] = self.model;
        let world = product(
            &matrix_from_quaternion(normalize(self.rotation)),
            &product(&scale, &local),
        );
        shifted(world, self.position)
    }
}

fn shifted(mut world: Matrix, Vec3(x, y, z): Vec3) -> Matrix {
    world[12] += x;
    world[13] += y;
    world[14] += z;
    world
}

const _: () = assert!(size_of::<Pose>() == 64 && std::mem::offset_of!(Pose, inverse) == 28);

pub(crate) fn four(bones: &[Pose; 4], t: f32) -> Matrix {
    let weights = spline(t);
    let mut sum = weights[0];
    let mut pose = bones[0];
    for i in 1..4 {
        sum += weights[i];
        if sum > 0. {
            pose = pose.blend(bones[i], weights[i] / sum);
        }
    }
    pose.matrix()
}

pub(crate) fn two(left: &Pose, right: &Pose, t: f32) -> Matrix {
    left.blend(*right, t).matrix()
}

pub(crate) fn display(
    initial: &Matrix,
    offset: &Vec3,
    model: f32,
    rotation: &Quaternion,
    position: &Vec3,
    scale: f32,
    attachment: bool,
) -> Matrix {
    let inv = std::array::from_fn(|i| initial[(i % 4) * 4 + i / 4]);
    let rest = *offset * -1.0 / model;
    if attachment {
        // Attached objects have their own scale. They follow the uninflated frame.
        let at = product(&inv, &translated(IDENTITY, rest));
        shifted(product(&matrix_from_quaternion(*rotation), &at), *position)
    } else {
        let pose = Pose {
            scale,
            model,
            inverse: relative_rotation(&inv),
            rotation: *rotation,
            rest,
            position: *position,
        };
        pose.blend(pose, 0.).matrix()
    }
}

pub(crate) fn capture(matrix: Option<&Matrix>, scale: f32, out: &mut Bone) {
    out.present = matrix.is_some();
    out.scale = scale;
    if let Some(m) = matrix {
        out.rotation = relative_rotation(m);
        out.translation = Vec3(m[12], m[13], m[14]);
    }
}

pub(crate) fn proxy_facing(input: &Vec3, out: &mut Vec3) -> bool {
    if input.dot(*input) > 1e-6 {
        *out = input.normalized();
        return out.0 * out.0 + out.2 * out.2 > 1e-6;
    }
    false
}

pub(crate) fn proxy_bone(
    bone: &Bone,
    controlled: bool,
    local_scale: f32,
    com: Option<&Vec3>,
    world: &mut Matrix,
) -> f32 {
    if let Some(center) = com {
        let rotation = matrix_from_quaternion(bone.rotation);
        *world = translated(rotation, bone.translation + point(&rotation, *center));
    }
    // Preserve hidden NPC limbs. An owner's first-person camera can hide
    // its own head, but other players must still see that head.
    if bone.scale > 0. || !controlled {
        bone.scale
    } else if local_scale > 0. {
        local_scale
    } else {
        1.
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "NetworkRig",
        links_use_connector_endpoints_and_respect_independent_roots,
        capture_and_handoff_keep_physics_and_visual_scales_separate,
        display_matrices_inflate_xy_while_attachment_keeps_unscaled_frame,
    );
    use super::*;

    #[cfg_attr(test, test)]
    fn links_use_connector_endpoints_and_respect_independent_roots() {
        let body = |a, b, present| Bind {
            ends: [a, b],
            origin: Vec3::ZERO,
            rotation: IDENTITY,
            present,
        };
        let mut bones = [
            body(0, 1, true),
            body(1, 2, false),
            body(2, 3, true),
            body(4, 5, true),
            body(1, 6, true),
        ];
        bones[2].origin = Vec3(1., 0., 0.);
        let points = std::array::from_fn::<_, 7, _>(|id| Vec3(id as f32, 0., 0.));
        let mut links = [Link {
            parent: 0,
            joint_in_parent: Vec3::ZERO,
            joint_in_child: Vec3::ZERO,
        }; 5];
        let mut order = [0; 5];
        build_links(&bones, &points, 2., &mut links, &mut order);
        assert_eq!(order, [0, 4, 2, 1, 3]);
        assert_eq!(links.map(|l| l.parent), [-1, -1, 0, -1, 0]);
        assert_eq!(links[2].joint_in_parent, Vec3(4., 0., 0.));
        assert_eq!(links[2].joint_in_child, Vec3(3., 0., 0.));
    }

    #[cfg_attr(test, test)]
    fn capture_and_handoff_keep_physics_and_visual_scales_separate() {
        let mut bone = Bone::default();
        let pos = Vec3(4., 5., 6.);
        let center = Vec3(2., 0., 1.);
        let rotation = Quaternion {
            axis: Vec3::UP,
            w: 0.,
        };
        let matrix = translated(matrix_from_quaternion(rotation), pos);
        capture(Some(&matrix), 0., &mut bone);
        assert_eq!(bone.translation, pos);
        let mut world = IDENTITY;
        assert_eq!(proxy_bone(&bone, true, 1.3, Some(&center), &mut world), 1.3);
        assert_eq!(&world[12..15], &[2., 5., 5.]);
        assert_eq!(proxy_bone(&bone, false, 1.3, None, &mut world), 0.);
        assert_eq!(proxy_bone(&bone, true, 0., None, &mut world), 1.);
        let mut direction = Vec3::ZERO;
        assert!(!proxy_facing(&Vec3::UP, &mut direction));
        assert_eq!(direction, Vec3::UP);
        assert!(proxy_facing(&Vec3(3., 0., 0.), &mut direction));
        assert_eq!(direction, Vec3(1., 0., 0.));
        assert!(!proxy_facing(&Vec3::ZERO, &mut direction));
        assert_eq!(direction, Vec3(1., 0., 0.));
    }

    #[cfg_attr(test, test)]
    fn display_matrices_inflate_xy_while_attachment_keeps_unscaled_frame() {
        let q = Quaternion {
            axis: Vec3::ZERO,
            w: 1.,
        };
        let offset = Vec3(1., 2., 3.);
        let position = Vec3(6., 6., 6.);
        let mut world = display(&IDENTITY, &offset, 2., &q, &position, 0.5, false);
        assert_eq!([world[0], world[5], world[10]], [1., 1., 2.]);
        assert_eq!(&world[12..15], &[5.5, 5., 3.]);
        world = display(&IDENTITY, &offset, 2., &q, &position, 0.5, true);
        assert_eq!([world[0], world[5], world[10]], [1., 1., 1.]);
        assert_eq!(&world[12..15], &[5.5, 5., 4.5]);
        let poses = std::array::from_fn(|i| Pose {
            scale: 1.,
            rest: Vec3::ZERO,
            position: Vec3(i as f32, 0., 0.),
            inverse: q,
            rotation: q,
            model: 1.,
        });
        world = four(&poses, 0.);
        assert_eq!(world[12], 1.);
        world = four(&poses, 1.);
        assert_eq!(world[12], 2.);
        world = two(&poses[1], &poses[2], 0.5);
        assert_eq!(world[12], 1.5);
    }
}
