//! AI/sample from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/sample.rs"]
mod ffi;
use crate::Ptr;

const SAMPLE_M_GEOM: usize = 8;
const SAMPLE_M_NAV_MESH: usize = 16;
const SAMPLE_M_NAV_QUERY: usize = 24;
const SAMPLE_M_CROWD: usize = 32;
const SAMPLE_M_TOOL: usize = 104;
const SAMPLE_M_TOOL_STATES: usize = 112;
const BUILD_SETTINGS_CELL_SIZE: usize = 0;
const SAMPLE_M_CELL_SIZE: usize = 44;
const BUILD_SETTINGS_CELL_HEIGHT: usize = 4;
const SAMPLE_M_CELL_HEIGHT: usize = 48;
const BUILD_SETTINGS_AGENT_HEIGHT: usize = 8;
const SAMPLE_M_AGENT_HEIGHT: usize = 52;
const BUILD_SETTINGS_AGENT_RADIUS: usize = 12;
const SAMPLE_M_AGENT_RADIUS: usize = 56;
const BUILD_SETTINGS_AGENT_MAX_CLIMB: usize = 16;
const SAMPLE_M_AGENT_MAX_CLIMB: usize = 60;
const BUILD_SETTINGS_AGENT_MAX_SLOPE: usize = 20;
const SAMPLE_M_AGENT_MAX_SLOPE: usize = 64;
const BUILD_SETTINGS_REGION_MIN_SIZE: usize = 24;
const SAMPLE_M_REGION_MIN_SIZE: usize = 68;
const BUILD_SETTINGS_REGION_MERGE_SIZE: usize = 28;
const SAMPLE_M_REGION_MERGE_SIZE: usize = 72;
const BUILD_SETTINGS_EDGE_MAX_LEN: usize = 32;
const SAMPLE_M_EDGE_MAX_LEN: usize = 76;
const BUILD_SETTINGS_EDGE_MAX_ERROR: usize = 36;
const SAMPLE_M_EDGE_MAX_ERROR: usize = 80;
const BUILD_SETTINGS_VERTS_PER_POLY: usize = 40;
const SAMPLE_M_VERTS_PER_POLY: usize = 84;
const BUILD_SETTINGS_DETAIL_SAMPLE_DIST: usize = 44;
const SAMPLE_M_DETAIL_SAMPLE_DIST: usize = 88;
const BUILD_SETTINGS_DETAIL_SAMPLE_MAX_ERROR: usize = 48;
const SAMPLE_M_DETAIL_SAMPLE_MAX_ERROR: usize = 92;
const BUILD_SETTINGS_PARTITION_TYPE: usize = 52;
const SAMPLE_M_PARTITION_TYPE: usize = 96;

// Sample::~Sample
pub(crate) unsafe extern "C" fn destroy_sample_sample(this: Ptr) {
    unsafe {
        ffi::dt_free_nav_mesh_query(*this.add(SAMPLE_M_NAV_QUERY).cast::<Ptr>());
        ffi::dt_free_nav_mesh(*this.add(SAMPLE_M_NAV_MESH).cast::<Ptr>());
        ffi::delete_sample_tool(*this.add(SAMPLE_M_TOOL).cast::<Ptr>());
        {
            let range1: Ptr = this.add(SAMPLE_M_TOOL_STATES);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((9i64 as isize) * 8);
            while begin1 != end1 {
                {
                    let tool_state: Ptr = begin1;
                    {
                        ffi::delete_sample_tool_state(*tool_state.cast::<Ptr>());
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
    }
}

// Sample::handleSettings
pub(crate) unsafe extern "C" fn sample_handle_settings(_this: Ptr) {
    {}
}

// Sample::handleTools
pub(crate) unsafe extern "C" fn sample_handle_tools(_this: Ptr) {
    {}
}

// Sample::handleDebugMode
pub(crate) unsafe extern "C" fn sample_handle_debug_mode(_this: Ptr) {
    {}
}

// Sample::handleRender
pub(crate) unsafe extern "C" fn sample_handle_render(_this: Ptr) {
    {}
}

// Sample::handleRenderOverlay
pub(crate) unsafe extern "C" fn sample_handle_render_overlay(
    _this: Ptr,
    _n: Ptr,
    _n_2: Ptr,
    _n_3: Ptr,
) {
    {}
}

// Sample::handleMeshChanged
pub(crate) unsafe extern "C" fn sample_handle_mesh_changed(this: Ptr, geom: Ptr) {
    unsafe {
        *this.add(SAMPLE_M_GEOM).cast::<Ptr>() = geom;
        let build_settings: Ptr = ffi::input_geom_get_build_settings(geom);
        if !build_settings.is_null() {
            *this.add(SAMPLE_M_CELL_SIZE).cast::<f32>() =
                *build_settings.add(BUILD_SETTINGS_CELL_SIZE).cast::<f32>();
            *this.add(SAMPLE_M_CELL_HEIGHT).cast::<f32>() =
                *build_settings.add(BUILD_SETTINGS_CELL_HEIGHT).cast::<f32>();
            *this.add(SAMPLE_M_AGENT_HEIGHT).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_AGENT_HEIGHT)
                .cast::<f32>();
            *this.add(SAMPLE_M_AGENT_RADIUS).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_AGENT_RADIUS)
                .cast::<f32>();
            *this.add(SAMPLE_M_AGENT_MAX_CLIMB).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_AGENT_MAX_CLIMB)
                .cast::<f32>();
            *this.add(SAMPLE_M_AGENT_MAX_SLOPE).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_AGENT_MAX_SLOPE)
                .cast::<f32>();
            *this.add(SAMPLE_M_REGION_MIN_SIZE).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_REGION_MIN_SIZE)
                .cast::<f32>();
            *this.add(SAMPLE_M_REGION_MERGE_SIZE).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_REGION_MERGE_SIZE)
                .cast::<f32>();
            *this.add(SAMPLE_M_EDGE_MAX_LEN).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_EDGE_MAX_LEN)
                .cast::<f32>();
            *this.add(SAMPLE_M_EDGE_MAX_ERROR).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_EDGE_MAX_ERROR)
                .cast::<f32>();
            *this.add(SAMPLE_M_VERTS_PER_POLY).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_VERTS_PER_POLY)
                .cast::<f32>();
            *this.add(SAMPLE_M_DETAIL_SAMPLE_DIST).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_DETAIL_SAMPLE_DIST)
                .cast::<f32>();
            *this.add(SAMPLE_M_DETAIL_SAMPLE_MAX_ERROR).cast::<f32>() = *build_settings
                .add(BUILD_SETTINGS_DETAIL_SAMPLE_MAX_ERROR)
                .cast::<f32>();
            *this.add(SAMPLE_M_PARTITION_TYPE).cast::<i32>() = *build_settings
                .add(BUILD_SETTINGS_PARTITION_TYPE)
                .cast::<i32>();
        }
    }
}

// Sample::collectSettings
pub(crate) unsafe extern "C" fn sample_collect_settings(this: Ptr, settings: Ptr) {
    unsafe {
        *settings.add(BUILD_SETTINGS_CELL_SIZE).cast::<f32>() =
            *this.add(SAMPLE_M_CELL_SIZE).cast::<f32>();
        *settings.add(BUILD_SETTINGS_CELL_HEIGHT).cast::<f32>() =
            *this.add(SAMPLE_M_CELL_HEIGHT).cast::<f32>();
        *settings.add(BUILD_SETTINGS_AGENT_HEIGHT).cast::<f32>() =
            *this.add(SAMPLE_M_AGENT_HEIGHT).cast::<f32>();
        *settings.add(BUILD_SETTINGS_AGENT_RADIUS).cast::<f32>() =
            *this.add(SAMPLE_M_AGENT_RADIUS).cast::<f32>();
        *settings.add(BUILD_SETTINGS_AGENT_MAX_CLIMB).cast::<f32>() =
            *this.add(SAMPLE_M_AGENT_MAX_CLIMB).cast::<f32>();
        *settings.add(BUILD_SETTINGS_AGENT_MAX_SLOPE).cast::<f32>() =
            *this.add(SAMPLE_M_AGENT_MAX_SLOPE).cast::<f32>();
        *settings.add(BUILD_SETTINGS_REGION_MIN_SIZE).cast::<f32>() =
            *this.add(SAMPLE_M_REGION_MIN_SIZE).cast::<f32>();
        *settings.add(BUILD_SETTINGS_REGION_MERGE_SIZE).cast::<f32>() =
            *this.add(SAMPLE_M_REGION_MERGE_SIZE).cast::<f32>();
        *settings.add(BUILD_SETTINGS_EDGE_MAX_LEN).cast::<f32>() =
            *this.add(SAMPLE_M_EDGE_MAX_LEN).cast::<f32>();
        *settings.add(BUILD_SETTINGS_EDGE_MAX_ERROR).cast::<f32>() =
            *this.add(SAMPLE_M_EDGE_MAX_ERROR).cast::<f32>();
        *settings.add(BUILD_SETTINGS_VERTS_PER_POLY).cast::<f32>() =
            *this.add(SAMPLE_M_VERTS_PER_POLY).cast::<f32>();
        *settings
            .add(BUILD_SETTINGS_DETAIL_SAMPLE_DIST)
            .cast::<f32>() = *this.add(SAMPLE_M_DETAIL_SAMPLE_DIST).cast::<f32>();
        *settings
            .add(BUILD_SETTINGS_DETAIL_SAMPLE_MAX_ERROR)
            .cast::<f32>() = *this.add(SAMPLE_M_DETAIL_SAMPLE_MAX_ERROR).cast::<f32>();
        *settings.add(BUILD_SETTINGS_PARTITION_TYPE).cast::<i32>() =
            *this.add(SAMPLE_M_PARTITION_TYPE).cast::<i32>();
    }
}

// Sample::handleClick
pub(crate) unsafe extern "C" fn sample_handle_click(this: Ptr, s: Ptr, p: Ptr, shift: bool) {
    unsafe {
        if !(*this.add(SAMPLE_M_TOOL).cast::<Ptr>()).is_null() {
            ffi::sample_tool_handle_click(*this.add(SAMPLE_M_TOOL).cast::<Ptr>(), s, p, shift);
        }
    }
}

// Sample::handleToggle
pub(crate) unsafe extern "C" fn sample_handle_toggle(this: Ptr) {
    unsafe {
        if !(*this.add(SAMPLE_M_TOOL).cast::<Ptr>()).is_null() {
            ffi::sample_tool_handle_toggle(*this.add(SAMPLE_M_TOOL).cast::<Ptr>());
        }
    }
}

// Sample::handleStep
pub(crate) unsafe extern "C" fn sample_handle_step(this: Ptr) {
    unsafe {
        if !(*this.add(SAMPLE_M_TOOL).cast::<Ptr>()).is_null() {
            ffi::sample_tool_handle_step(*this.add(SAMPLE_M_TOOL).cast::<Ptr>());
        }
    }
}

// Sample::handleBuild
pub(crate) unsafe extern "C" fn sample_handle_build(_this: Ptr) -> bool {
    true
}

// Sample::handleUpdate
pub(crate) unsafe extern "C" fn sample_handle_update(this: Ptr, dt: f32) {
    unsafe {
        if !(*this.add(SAMPLE_M_TOOL).cast::<Ptr>()).is_null() {
            ffi::sample_tool_handle_update(*this.add(SAMPLE_M_TOOL).cast::<Ptr>(), dt);
        }
        ffi::sample_update_tool_states(this, dt);
    }
}

// Sample::updateToolStates
pub(crate) unsafe extern "C" fn sample_update_tool_states(this: Ptr, dt: f32) {
    unsafe {
        {
            let range1: Ptr = this.add(SAMPLE_M_TOOL_STATES);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((9i64 as isize) * 8);
            while begin1 != end1 {
                {
                    let tool_state: Ptr = begin1;
                    {
                        if !(*tool_state.cast::<Ptr>()).is_null() {
                            ffi::sample_tool_state_handle_update(*tool_state.cast::<Ptr>(), dt);
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
    }
}

unsafe extern "C" fn read_geom(p: Ptr) -> Ptr {
    unsafe { p.add(SAMPLE_M_GEOM).cast::<Ptr>().read() }
}

unsafe extern "C" fn read_nav_mesh(p: Ptr) -> Ptr {
    unsafe { p.add(SAMPLE_M_NAV_MESH).cast::<Ptr>().read() }
}

unsafe extern "C" fn read_nav_query(p: Ptr) -> Ptr {
    unsafe { p.add(SAMPLE_M_NAV_QUERY).cast::<Ptr>().read() }
}

unsafe extern "C" fn read_crowd(p: Ptr) -> Ptr {
    unsafe { p.add(SAMPLE_M_CROWD).cast::<Ptr>().read() }
}

unsafe extern "C" fn read_agent_radius(p: Ptr) -> f32 {
    unsafe { p.add(SAMPLE_M_AGENT_RADIUS).cast::<f32>().read() }
}

unsafe extern "C" fn read_agent_height(p: Ptr) -> f32 {
    unsafe { p.add(SAMPLE_M_AGENT_HEIGHT).cast::<f32>().read() }
}

unsafe extern "C" fn read_agent_max_climb(p: Ptr) -> f32 {
    unsafe { p.add(SAMPLE_M_AGENT_MAX_CLIMB).cast::<f32>().read() }
}

crate::class::root_class!("6Sample";
    destroy_sample_sample,
    delete,
    sample_handle_settings,
    sample_handle_tools,
    sample_handle_debug_mode,
    sample_handle_click,
    sample_handle_toggle,
    sample_handle_step,
    sample_handle_render,
    sample_handle_render_overlay,
    sample_handle_mesh_changed,
    sample_handle_build,
    sample_handle_update,
    sample_collect_settings,
    read_geom,
    read_nav_mesh,
    read_nav_query,
    read_crowd,
    read_agent_radius,
    read_agent_height,
    read_agent_max_climb);

unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        destroy_sample_sample(p);
        crate::view::allocations::delete_scalar::<192>(p);
    }
}
