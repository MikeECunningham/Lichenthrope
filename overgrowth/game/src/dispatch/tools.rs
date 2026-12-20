//! SDK member signatures for tools. See the member constants in game/abi.
use crate::Ptr;

dispatch! {
    "tools";
    sample_get_agent_height[19]() -> f32;
    sample_get_agent_radius[18]() -> f32;
    sample_get_nav_mesh_query[16]() -> Ptr;
    sample_get_nav_mesh[15]() -> Ptr;
    c_debugger_set_engine[19](a0: Ptr);
    disk_file_descriptor_read_bytes[0](a0: Ptr, a1: i32) -> bool;
    disk_file_descriptor_write_bytes[1](a0: Ptr, a1: i32) -> bool;
    du_file_io_is_reading[3]() -> bool;
    du_file_io_is_writing[2]() -> bool;
    du_file_io_read[5](a0: Ptr, a1: u64) -> bool;
    du_file_io_write[4](a0: Ptr, a1: u64) -> bool;
    rc_accumulated[7](label: u32) -> i32;
    rc_reset_timers[4]();
    rc_log[3](kind: u32, text: Ptr, length: i32);
    mem_write_file_descriptor_write_bytes[1](a0: Ptr, a1: i32) -> bool;
    sample_tool_handle_click[6](a0: Ptr, a1: Ptr, a2: bool);
    sample_tool_handle_step[10]();
    sample_tool_handle_toggle[9]();
    sample_tool_handle_update[11](a0: f32);
    sample_tool_init[3](a0: Ptr);
    sample_tool_state_handle_render[4]();
    sample_tool_state_handle_render_overlay[5](a0: Ptr, a1: Ptr, a2: Ptr);
    sample_tool_state_handle_update[6](a0: f32);
    sample_tool_state_init[2](a0: Ptr);
    sample_tool_state_reset[3]();
    ti_xml_node_to_comment[12]() -> Ptr;
}
