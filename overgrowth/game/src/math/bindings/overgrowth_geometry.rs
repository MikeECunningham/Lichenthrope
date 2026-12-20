// Imports for Math/overgrowth_geometry. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::math::overgrowth_geometry::face_axis as face_axis;
unsafe extern "C" {
    #[link_name = "lich_geometry_axis"] pub(super) fn lich_geometry_axis(a0: i32, a1: i32, a2: Ptr);
    #[link_name = "lich_geometry_point"] pub(super) fn lich_geometry_point(a0: Ptr, a1: Ptr, a2: i32, a3: bool, a4: Ptr);
    #[link_name = "lich_geometry_box_line"] pub(super) fn lich_geometry_box_line(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr, a4: Ptr, a5: Ptr) -> i32;
    #[link_name = "lich_geometry_nearest"] pub(super) fn lich_geometry_nearest(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr) -> i32;
    #[link_name = "lich_geometry_hit_face"] pub(super) fn lich_geometry_hit_face(a0: Ptr) -> i32;
    #[link_name = "lich_geometry_in_face"] pub(super) fn lich_geometry_in_face(a0: Ptr, a1: Ptr, a2: Ptr, a3: i32, a4: f32) -> i32;
    #[link_name = "lich_geometry_ray_plane"] pub(super) fn lich_geometry_ray_plane(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr) -> f32;
    #[link_name = "lich_geometry_ray_line"] pub(super) fn lich_geometry_ray_line(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr, a4: Ptr) -> i32;
    #[link_name = "lich_geometry_angle"] pub(super) fn lich_geometry_angle(a0: Ptr, a1: Ptr) -> f32;
}
