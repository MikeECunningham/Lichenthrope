pub(super) use crate::ai::input_geom::build_settings as input_geom_get_build_settings;
// Imports for AI/sample. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::ai::sample::sample_update_tool_states as sample_update_tool_states;

unsafe extern "C" {
    #[link_name = "lich_query_delete"] pub(super) fn dt_free_nav_mesh_query(a0: Ptr);
    #[link_name = "lich_tiles_free"] pub(super) fn dt_free_nav_mesh(a0: Ptr);
}
pub(super) use crate::dispatch::tools::sample_tool_handle_click as sample_tool_handle_click;
pub(super) use crate::dispatch::tools::sample_tool_handle_toggle as sample_tool_handle_toggle;
pub(super) use crate::dispatch::tools::sample_tool_handle_step as sample_tool_handle_step;
pub(super) use crate::dispatch::tools::sample_tool_handle_update as sample_tool_handle_update;
pub(super) use crate::dispatch::tools::sample_tool_state_handle_update as sample_tool_state_handle_update;
pub(super) use crate::view::delete::sample_tool as delete_sample_tool;
pub(super) use crate::view::delete::sample_tool_state as delete_sample_tool_state;
