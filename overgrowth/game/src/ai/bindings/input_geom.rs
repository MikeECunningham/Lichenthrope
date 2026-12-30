pub(super) use crate::ai::input_geom::copy_position as rc_vcopy;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_verts as rc_mesh_loader_obj_get_verts;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_vert_count as rc_mesh_loader_obj_get_vert_count;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_tris as rc_mesh_loader_obj_get_tris;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_tri_count as rc_mesh_loader_obj_get_tri_count;
// Imports for AI/input_geom. Keep the C ABI signatures in sync with the storage bindings.


pub(super) use crate::nav_chunks::build as rc_create_chunky_tri_mesh;
pub(super) use crate::nav_input::lich_nav_raycast;
pub(super) use crate::view::factory::rc_mesh_loader_obj as new_rc_mesh_loader_obj;
pub(super) use crate::view::delete::rc_mesh_loader_obj as delete_rc_mesh_loader_obj;
pub(super) use crate::view::allocations::new_chunks as new_rc_chunky_tri_mesh;
pub(super) use crate::view::allocations::delete_chunks as delete_rc_chunky_tri_mesh;
