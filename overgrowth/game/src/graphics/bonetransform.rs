//! Graphics/bonetransform from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: bonetransform.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

// The x86-64 SDK returns a vec3 in registers. A pose and a 4x4 matrix
// each use the caller-provided output address. Initialize that storage
// without forming a Rust reference to an uninitialized C++ object.
use crate::Ptr;
use crate::movement::rotation::world_bone;
use crate::movement::{BoneTransform, Quaternion, Vec3};
const _: () = {
    assert!(std::mem::size_of::<BoneTransform>() == 28);
    assert!(std::mem::offset_of!(BoneTransform, origin) == 16);
    assert!(std::mem::size_of::<Vec3>() == 12);
    assert!(std::mem::size_of::<Quaternion>() == 16);
};

impl BoneTransform {
    fn same(self, b: Self) -> bool {
        self.origin == b.origin && self.rotation == b.rotation
    }
}

#[inline]
unsafe fn read(p: Ptr) -> BoneTransform {
    unsafe { p.cast::<BoneTransform>().read() }
}
#[inline]
unsafe fn write(p: Ptr, value: BoneTransform) -> Ptr {
    unsafe {
        p.cast::<BoneTransform>().write(value);
    }
    p
}

pub(crate) unsafe fn init(out: Ptr) {
    unsafe {
        write(out, BoneTransform::IDENTITY);
    }
}

pub(crate) unsafe extern "C" fn from_matrix(out: Ptr, matrix: Ptr) {
    unsafe {
        write(out, BoneTransform::from_matrix(&*matrix.cast()));
    }
}

unsafe extern "C" fn point_value(bone: Ptr, point: Ptr) -> Vec3 {
    unsafe { read(bone).point(point.cast::<Vec3>().read()) }
}

pub(crate) unsafe extern "C" fn bone_transform_assign(this: Ptr, matrix: Ptr) -> Ptr {
    unsafe {
        from_matrix(this, matrix);
        this
    }
}

pub(crate) unsafe extern "C" fn bone_transform_get_mat4(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        output.cast::<[f32; 16]>().write(read(this).matrix());
        output
    }
}

pub(crate) unsafe extern "C" fn invert(output: Ptr, transform: Ptr) -> Ptr {
    unsafe { write(output, read(transform).inverse()) }
}

pub(crate) unsafe extern "C" fn star(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe { write(output, read(a).compose(read(b))) }
}

pub(crate) unsafe extern "C" fn star_2(output: Ptr, rotation: Ptr, bone: Ptr) -> Ptr {
    unsafe {
        write(
            output,
            read(bone).rotated_by(rotation.cast::<Quaternion>().read()),
        )
    }
}

pub(crate) unsafe extern "C" fn star_3(output: Ptr, bone: Ptr, point: Ptr) -> Ptr {
    unsafe {
        output.cast::<Vec3>().write(point_value(bone, point));
        output
    }
}

pub(crate) unsafe extern "C" fn mix(output: Ptr, a: Ptr, b: Ptr, alpha: f32) -> Ptr {
    unsafe { write(output, read(a).blend(read(b), alpha)) }
}

pub(crate) unsafe extern "C" fn equal(a: Ptr, b: Ptr) -> bool {
    unsafe { read(a).same(read(b)) }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Bone transforms",
        translation_lives_in_the_fourth_column,
        rotation_direction_uses_the_engine_column_order,
        inversion_uses_conjugate_even_for_nonunit_rotation,
        quaternion_product_rotates_translation_before_composition,
        opposite_signs_compare_unequal_even_for_the_same_rotation,
        one_bone_query_resolves_late_parents_and_stops_on_invalid_chains
    );
    use super::*;
    use crate::movement::rotation::{matrix_from_quaternion, relative_rotation};

    fn half_turn() -> BoneTransform {
        BoneTransform {
            rotation: Quaternion {
                axis: Vec3(0.0, 1.0, 0.0),
                w: 0.0,
            },
            origin: Vec3(4.0, 1.0, -2.0),
        }
    }

    #[cfg_attr(test, test)]
    fn translation_lives_in_the_fourth_column() {
        let bone = half_turn();
        let matrix = bone.matrix();
        assert_eq!(&matrix[12..], &[4.0, 1.0, -2.0, 1.0]);
        assert_eq!([matrix[0], matrix[5], matrix[10]], [-1.0, 1.0, -1.0]);
        let decoded = BoneTransform::from_matrix(&matrix);
        assert!(bone.same(decoded));
    }

    #[cfg_attr(test, test)]
    fn rotation_direction_uses_the_engine_column_order() {
        let q = Quaternion {
            axis: Vec3(0.5, 0.5, 0.5),
            w: 0.5,
        };
        let matrix = matrix_from_quaternion(q);
        assert_eq!(&matrix[0..3], &[0.0, 1.0, 0.0]);
        assert_eq!(&matrix[4..7], &[0.0, 0.0, 1.0]);
        assert_eq!(&matrix[8..11], &[1.0, 0.0, 0.0]);
        assert_eq!(relative_rotation(&matrix), q);
    }

    #[cfg_attr(test, test)]
    fn inversion_uses_conjugate_even_for_nonunit_rotation() {
        let mut bone = half_turn();
        bone.rotation.axis.1 = 2.0;
        let inverse = bone.inverse();
        assert_eq!(inverse.rotation.axis.1, -2.0);
        assert_eq!(inverse.origin, Vec3(4.0, -1.0, -2.0));
        let point = Vec3(9.0, 2.0, 6.0);
        assert_eq!(inverse.point(bone.point(point)), point);
        assert_eq!(matrix_from_quaternion(bone.rotation)[0], -7.0);
    }

    #[cfg_attr(test, test)]
    fn quaternion_product_rotates_translation_before_composition() {
        let parent = half_turn();
        let child = BoneTransform {
            origin: Vec3(1.0, 2.0, 3.0),
            ..BoneTransform::IDENTITY
        };
        let world = child.rotated_by(parent.rotation);
        assert_eq!(world.origin, Vec3(-1.0, 2.0, -3.0));
        let world = parent.compose(child);
        assert_eq!(world.origin, Vec3(3.0, 3.0, -5.0));
        let result = world.point(Vec3(1.0, 0.0, 0.0));
        assert_eq!(result, Vec3(2.0, 3.0, -5.0));
    }

    #[cfg_attr(test, test)]
    fn opposite_signs_compare_unequal_even_for_the_same_rotation() {
        let mut value = half_turn();
        unsafe {
            init((&raw mut value).cast());
        }
        assert!(value.same(BoneTransform::IDENTITY));
        value.rotation.w = -1.0;
        assert!(!value.same(BoneTransform::IDENTITY));
    }

    #[cfg_attr(test, test)]
    fn one_bone_query_resolves_late_parents_and_stops_on_invalid_chains() {
        let root = half_turn();
        let child = BoneTransform {
            origin: Vec3(1.0, 0.0, 0.0),
            ..BoneTransform::IDENTITY
        };
        let local = [child, child, root];

        for (parents, expected) in [
            ([1, 2, -1], Vec3(2.0, 1.0, -2.0)),
            ([1, 0, -1], Vec3::ZERO),
            ([8, 2, -1], Vec3::ZERO),
        ] {
            let out = world_bone(&local, &parents, 0, &[], &mut Vec::new());
            assert_eq!(out.origin, expected);
        }
    }
}

pub(crate) unsafe fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        write(dst, read(src));
    }
}
