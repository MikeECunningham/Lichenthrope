// Imports for Objects/navmeshhintobject. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::camera::camera_get_flags as camera_get_flags;
pub(super) use crate::graphics::vbocontainer::vbo_container_valid as vbo_container_valid;
pub(super) use crate::graphics::vbocontainer::vbo_container_fill as vbo_container_fill;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_line_object as debug_draw_add_line_object;

pub(super) use crate::globals::global_g_debug_runtime_disable_navmesh_hint_object_draw;
pub(super) use crate::objects::object::transform as object_get_transform;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_set_from_desc,
};

crate::view::vector::bind!(crate::view::records::POSITION, vector_push_back, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::borrow::second as reference_counter_get;
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
