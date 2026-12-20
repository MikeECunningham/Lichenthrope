// Imports for Objects/navmeshregionobject. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::graphics::camera::camera_get_flags as camera_get_flags;

pub(super) use crate::math::mat4::mat4_star_3 as mat4_star;
pub(super) use crate::objects::object::transform as object_get_transform;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_set_from_desc,
};
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
