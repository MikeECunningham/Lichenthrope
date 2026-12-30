// Copyright 2022 Wolfire Games LLC. Original geometry by Phillip Isola.
// SPDX-License-Identifier: Apache-2.0
//! Port of Math/overgrowth_geometry.cpp. These box queries use the editor's
//! face order and oriented tangent axes. Both the face order and the strict
//! comparison of distances matter for selecting edges shared by two faces.
//! All FFI vectors borrow three contiguous floats. The adapter provides
//! disjoint temporary outputs in case a native caller aliases its arguments.

use crate::collision::{dot, sub};
use crate::physics::scalar;
use std::array::from_fn;

type V = [f32; 3];
const TO_DEGREES: f32 = (180.0 / std::f64::consts::PI) as f32;
const NORMAL_TOLERANCE: f32 = 0.01;

#[derive(Clone, Copy)]
struct Face {
    normal: V,
    tangent: V,
    bitangent: V,
}
const X: V = [1., 0., 0.];
const Y: V = [0., 1., 0.];
const Z: V = [0., 0., 1.];
const NEG_X: V = [-1., 0., 0.];
const NEG_Y: V = [0., -1., 0.];
const NEG_Z: V = [0., 0., -1.];
const FACES: [Face; 6] = [
    Face {
        normal: Z,
        tangent: NEG_X,
        bitangent: NEG_Y,
    },
    Face {
        normal: NEG_Z,
        tangent: X,
        bitangent: NEG_Y,
    },
    Face {
        normal: NEG_X,
        tangent: NEG_Z,
        bitangent: NEG_Y,
    },
    Face {
        normal: X,
        tangent: Z,
        bitangent: NEG_Y,
    },
    Face {
        normal: NEG_Y,
        tangent: NEG_X,
        bitangent: NEG_Z,
    },
    Face {
        normal: Y,
        tangent: X,
        bitangent: NEG_Z,
    },
];
const CORNERS: [V; 8] = [
    [-0.5, -0.5, 0.5],
    [0.5, -0.5, 0.5],
    [0.5, 0.5, 0.5],
    [-0.5, 0.5, 0.5],
    [-0.5, -0.5, -0.5],
    [0.5, -0.5, -0.5],
    [0.5, 0.5, -0.5],
    [-0.5, 0.5, -0.5],
];

fn length(v: V) -> f32 {
    scalar::sqrt(dot(v, v))
}
fn unit(v: V) -> V {
    let squared = dot(v, v);
    if squared == 0. {
        return [0.; 3];
    }
    let len = scalar::sqrt(squared);
    v.map(|x| x / len)
}
fn along(origin: V, dir: V, t: f32) -> V {
    from_fn(|i| origin[i] + dir[i] * t)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    center: V,
    dims: V,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hit {
    point: V,
    normal: V,
    distance: f32,
}
impl Bounds {
    fn plane(self, face: &Face) -> V {
        from_fn(|i| self.center[i] + face.normal[i] * self.dims[i] * 0.5)
    }

    fn corner(self, offset: V) -> V {
        from_fn(|i| self.center[i] + self.dims[i] * offset[i])
    }

    fn nearest(self, point: V) -> (i32, f32) {
        // Compare actual distances. Comparing squares can break a tie that
        // was rounded to the same f32 length by the original game.
        let mut nearest = (0, f32::MAX);
        for (i, offset) in CORNERS.into_iter().enumerate() {
            let distance = length(sub(self.corner(offset), point));
            if i == 0 || distance < nearest.1 {
                nearest = (i as i32, distance);
            }
        }
        nearest
    }

    fn in_face(self, point: V, face: &Face, shrink: f32) -> bool {
        let offset = sub(point, self.plane(face));
        [face.tangent, face.bitangent]
            .into_iter()
            .all(|axis| dot(offset, axis).abs() <= dot(self.dims, axis).abs() * 0.5 * shrink)
    }

    fn intersect_face(self, start: V, dir: V, limit: f32, face: &Face) -> Option<Hit> {
        let origin = self.plane(face);
        let distance = ray_plane(start, dir, origin, face.normal);
        if distance > limit || distance < 0. {
            return None;
        }
        let point = along(start, dir, distance);
        let offset = sub(point, origin);
        // Preserve the rejection test rather than inverting in_face:
        // unordered projections in the native private helper fall through.
        for axis in [face.tangent, face.bitangent] {
            if dot(offset, axis).abs() > dot(self.dims, axis).abs() * 0.5 {
                return None;
            }
        }
        Some(Hit {
            point,
            normal: face.normal,
            distance,
        })
    }

    fn intersect(self, start: V, end: V) -> Option<Hit> {
        let delta = sub(end, start);
        let dir = unit(delta);
        let limit = length(delta);
        let mut nearest = None;
        let mut distance = f32::MAX;
        for face in &FACES {
            if let Some(hit) = self.intersect_face(start, dir, limit, face)
                && hit.distance >= 0.
                && hit.distance < distance
            {
                distance = hit.distance;
                nearest = Some(hit);
            }
        }
        nearest
    }
}

fn face_index(normal: V) -> i32 {
    FACES
        .iter()
        .position(|face| {
            face.normal
                .iter()
                .zip(normal)
                .all(|(axis, n)| axis + NORMAL_TOLERANCE >= n && axis - NORMAL_TOLERANCE <= n)
        })
        .map_or(-1, |i| i as i32)
}

/// Distances are signed along the supplied direction. Preserve the sentinel
/// for a parallel ray even when the start lies exactly on the plane.
pub(crate) fn ray_plane(start: V, dir: V, point: V, normal: V) -> f32 {
    let projection = dot(dir, normal);
    if projection == 0. {
        return -1.;
    }
    (dot(point, normal) - dot(start, normal)) / projection
}

/// Paul Bourke's closest points on infinite lines, as used in the editor.
/// The native game tests exact parallelism without an epsilon.
fn closest_lines(a: V, b: V, c: V, d: V) -> Option<(V, V)> {
    let p13 = sub(a, c);
    let p43 = sub(d, c);
    let p21 = sub(b, a);
    let d1343 = dot(p13, p43);
    let d4321 = dot(p43, p21);
    let d1321 = dot(p13, p21);
    let d4343 = dot(p43, p43);
    let d2121 = dot(p21, p21);
    let denominator = d2121 * d4343 - d4321 * d4321;
    if denominator == 0. {
        return None;
    }
    let numerator = d1343 * d4321 - d1321 * d4343;
    let mua = numerator / denominator;
    if d4343 == 0. {
        return None;
    }
    let mub = (d1343 + d4321 * mua) / d4343;
    Some((along(a, p21, mua), along(c, p43, mub)))
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_axis(index: i32, axis: i32, out: &mut V) {
    *out = FACES
        .get(index as usize)
        .map_or([0.; 3], |face| match axis {
            0 => face.normal,
            1 => face.tangent,
            _ => face.bitangent,
        });
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_point(center: &V, dims: &V, index: i32, plane: bool, out: &mut V) {
    let bounds = Bounds {
        center: *center,
        dims: *dims,
    };
    *out = if plane {
        FACES
            .get(index as usize)
            .map_or(*center, |face| bounds.plane(face))
    } else {
        CORNERS
            .get(index as usize)
            .map_or(*center, |v| bounds.corner(*v))
    };
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_nearest(center: &V, dims: &V, point: &V, distance: &mut f32) -> i32 {
    let (i, d) = Bounds {
        center: *center,
        dims: *dims,
    }
    .nearest(*point);
    *distance = d;
    i
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_hit_face(normal: &V) -> i32 {
    face_index(*normal)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_in_face(
    center: &V,
    dims: &V,
    point: &V,
    index: i32,
    shrink: f32,
) -> i32 {
    let bounds = Bounds {
        center: *center,
        dims: *dims,
    };
    i32::from(
        FACES
            .get(index as usize)
            .is_some_and(|face| bounds.in_face(*point, face, shrink)),
    )
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_box_line(
    center: &V,
    dims: &V,
    start: &V,
    end: &V,
    point: &mut V,
    normal: &mut V,
) -> i32 {
    let bounds = Bounds {
        center: *center,
        dims: *dims,
    };
    let Some(hit) = bounds.intersect(*start, *end) else {
        return -1;
    };
    *point = hit.point;
    *normal = hit.normal;
    1
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_geometry_box_face(
    center: &V,
    dims: &V,
    start: &V,
    end: &V,
    index: i32,
    point: &mut V,
    normal: &mut V,
) -> f32 {
    let bounds = Bounds {
        center: *center,
        dims: *dims,
    };
    let Some(face) = FACES.get(index as usize) else {
        return -1.;
    };
    let delta = sub(*end, *start);
    let Some(hit) = bounds.intersect_face(*start, unit(delta), length(delta), face) else {
        return -1.;
    };
    *point = hit.point;
    *normal = hit.normal;
    hit.distance
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_geometry_equal(a: &V, da: &V, b: &V, db: &V) -> i32 {
    i32::from(a == b && da == db)
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_geometry_lines(
    a: &V,
    b: &V,
    c: &V,
    d: &V,
    pa: Option<&mut V>,
    pb: Option<&mut V>,
) -> i32 {
    let Some((first, second)) = closest_lines(*a, *b, *c, *d) else {
        return 0;
    };
    if let Some(out) = pa {
        *out = first;
    }
    if let Some(out) = pb {
        *out = second;
    }
    1
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_ray_plane(start: &V, dir: &V, point: &V, normal: &V) -> f32 {
    ray_plane(*start, *dir, *point, *normal)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_ray_line(
    start: &V,
    dir: &V,
    point: &V,
    normal: &V,
    out: Option<&mut V>,
) -> i32 {
    // Rebuild the endpoints first. At large world coordinates the resulting
    // subtraction may round away a small direction component.
    let b = from_fn(|i| start[i] + dir[i]);
    let d = from_fn(|i| point[i] + normal[i]);
    lich_geometry_lines(start, &b, point, &d, None, out)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_geometry_angle(a: &V, b: &V) -> f32 {
    let cosine = dot(unit(*a), unit(*b)).clamp(-1., 1.);
    TO_DEGREES * scalar::acos(cosine)
}

#[cfg(test)]
mod tests {
    use super::*;
    const ORIGIN: V = [0.; 3];
    const CUBE: Bounds = Bounds {
        center: ORIGIN,
        dims: [2.; 3],
    };

    #[test]
    fn nearest_corner_and_shared_edge_use_first_equal_distance() {
        assert_eq!(CUBE.nearest(ORIGIN), (0, scalar::sqrt(3.)));
        let edge = [1., 0., 1.];
        let hit = CUBE.intersect(edge, ORIGIN).unwrap();
        assert_eq!(hit.point, edge);
        assert_eq!(hit.normal, Z);
        assert_eq!(hit.distance, 0.);
        assert_eq!(CUBE.nearest([1., 1., -1.]), (6, 0.));
    }

    #[test]
    fn finite_segment_can_hit_either_side_or_start_inside() {
        let left = [-4., 0., 0.];
        let right = [4., 0., 0.];
        let entry = CUBE.intersect(left, right).unwrap();
        assert_eq!(
            entry,
            Hit {
                point: NEG_X,
                normal: NEG_X,
                distance: 3.
            }
        );
        let reverse = CUBE.intersect(right, left).unwrap();
        assert_eq!(
            reverse,
            Hit {
                point: X,
                normal: X,
                distance: 3.
            }
        );
        let exit = CUBE.intersect(ORIGIN, right).unwrap();
        assert_eq!(
            exit,
            Hit {
                point: X,
                normal: X,
                distance: 1.
            }
        );
        assert!(CUBE.intersect(ORIGIN, [0.99, 0., 0.]).is_none());
        assert!(CUBE.intersect(ORIGIN, ORIGIN).is_none());
        assert!(CUBE.intersect([1.01, 0., 2.0], [1.01, 0., -2.]).is_none());
    }

    #[test]
    fn projection_uses_tangent_extent_and_normal_tolerance() {
        let face = &FACES[0];
        let box_ = Bounds {
            center: [1., 2., 3.],
            dims: [4., -2., 6.],
        };
        assert!(box_.in_face([2., 2.5, 900.], face, 0.5));
        assert!(!box_.in_face([2., 2.5001, 6.], face, 0.5));
        assert_eq!(face_index([0.01, -0.01, 0.99]), 0);
        assert_eq!(face_index([0.010001, 0., 1.]), -1);
        assert_eq!(face_index([f32::NAN, 0., 1.]), -1);
        for (i, f) in FACES.iter().enumerate() {
            assert_eq!(face_index(f.normal), i as i32);
        }
    }

    #[test]
    fn rejected_queries_preserve_output_buffers() {
        let (mut point, mut normal) = (Z, NEG_Y);
        assert_eq!(
            lich_geometry_box_line(
                &ORIGIN,
                &CUBE.dims,
                &ORIGIN,
                &ORIGIN,
                &mut point,
                &mut normal
            ),
            -1
        );
        assert_eq!((point, normal), (Z, NEG_Y));
        assert_eq!(
            lich_geometry_lines(
                &ORIGIN,
                &X,
                &Y,
                &[1., 1., 0.],
                Some(&mut point),
                Some(&mut normal)
            ),
            0
        );
        assert_eq!((point, normal), (Z, NEG_Y));
        assert_eq!(
            lich_geometry_lines(&ORIGIN, &X, &Y, &[0., 1., 2.], None, None),
            1
        );
        assert_eq!(ray_plane(ORIGIN, X, Y, Z), -1.);
    }

    #[test]
    fn ray_line_uses_unclamped_closest_point_and_rounded_endpoints() {
        let mut result = ORIGIN;
        assert_eq!(
            lich_geometry_ray_line(&ORIGIN, &X, &[-3., 2., 4.], &Y, Some(&mut result)),
            1
        );
        assert_eq!(result, [-3., 0., 4.]);
        // At 2^25 the endpoint cannot represent the 1-unit displacement.
        assert_eq!(
            lich_geometry_ray_line(&[33554432., 0., 0.], &X, &ORIGIN, &Y, Some(&mut result)),
            0
        );
        assert_eq!(result, [-3., 0., 4.]);
    }

    #[test]
    fn degree_conversion_and_zero_vector() {
        for (a, b, expected) in [(X, X, 0.), (X, NEG_X, 180.), (Z, Y, 90.), (ORIGIN, Y, 90.)] {
            assert_eq!(lich_geometry_angle(&a, &b), expected);
        }
    }
}
