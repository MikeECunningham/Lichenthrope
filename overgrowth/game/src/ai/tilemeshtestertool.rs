//! AI/tilemeshtestertool from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/tilemeshtestertool.rs"]
mod ffi;
use crate::navigation::inspector as query;
use crate::{Ptr, Storage, array_element, c_text};

const TILE_MESH_TESTER_TOOL_M_SAMPLE: usize = 8;
const TILE_MESH_TESTER_TOOL_M_NAV_MESH: usize = 16;
const TILE_MESH_TESTER_TOOL_M_NAV_QUERY: usize = 24;
const TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS: usize = 292;
const TILE_MESH_TESTER_TOOL_M_TOOL_MODE: usize = 296;
const TILE_MESH_TESTER_TOOL_M_START_REF: usize = 300;
const TILE_MESH_TESTER_TOOL_M_END_REF: usize = 304;
const TILE_MESH_TESTER_TOOL_M_NPOLYS: usize = 2356;
const TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH: usize = 6712;
const TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH: usize = 31304;
const TILE_MESH_TESTER_TOOL_M_HIT_RESULT: usize = 32180;
const TILE_MESH_TESTER_TOOL_M_DISTANCE_TO_WALL: usize = 32184;
const TILE_MESH_TESTER_TOOL_M_SPOS_SET: usize = 32196;
const TILE_MESH_TESTER_TOOL_M_EPOS_SET: usize = 32197;
const TILE_MESH_TESTER_TOOL_M_PATH_ITER_NUM: usize = 32200;
const TILE_MESH_TESTER_TOOL_M_STEER_POINT_COUNT: usize = 33400;
const TILE_MESH_TESTER_TOOL_M_FILTER: usize = 32;
const TILE_MESH_TESTER_TOOL_M_POLY_PICK_EXT: usize = 6716;
const TILE_MESH_TESTER_TOOL_M_NEIGHBOURHOOD_RADIUS: usize = 32188;
const TILE_MESH_TESTER_TOOL_M_RANDOM_RADIUS: usize = 32192;
const TILE_MESH_TESTER_TOOL_M_SPOS: usize = 32132;
const TILE_MESH_TESTER_TOOL_M_EPOS: usize = 32144;
const TILE_MESH_TESTER_TOOL_M_POLYS: usize = 308;
const TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT: usize = 33228;
const TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS: usize = 32204;
const TILE_MESH_TESTER_TOOL_M_ITER_POS: usize = 33244;
const TILE_MESH_TESTER_TOOL_M_TARGET_POS: usize = 33268;
const TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH: usize = 6728;
const TILE_MESH_TESTER_TOOL_M_PREV_ITER_POS: usize = 33232;
const TILE_MESH_TESTER_TOOL_M_STEER_POINTS: usize = 33280;
const TILE_MESH_TESTER_TOOL_M_STEER_POS: usize = 33256;
const TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH: usize = 2360;
const TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_FLAGS: usize = 5432;
const TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_POLYS: usize = 5688;
const TILE_MESH_TESTER_TOOL_M_HIT_POS: usize = 32156;
const TILE_MESH_TESTER_TOOL_M_HIT_NORMAL: usize = 32168;
const TILE_MESH_TESTER_TOOL_M_PARENT: usize = 1332;
const TILE_MESH_TESTER_TOOL_M_QUERY_POLY: usize = 31308;
const DT_STRAIGHTPATH_OFFMESH_CONNECTION: u32 = 4u32;
const TOOLMODE_PATHFIND_FOLLOW: u32 = 0u32;
const SAMPLE_POLYAREA_GROUND: u32 = 1u32;
const SAMPLE_POLYAREA_WATER: u32 = 2u32;
const SAMPLE_POLYAREA_ROAD: u32 = 3u32;
const SAMPLE_POLYAREA_DOOR: u32 = 4u32;
const SAMPLE_POLYAREA_GRASS: u32 = 5u32;
const SAMPLE_POLYAREA_JUMP1: u32 = 6u32;
const SAMPLE_POLYAREA_JUMP2: u32 = 7u32;
const SAMPLE_POLYAREA_JUMP3: u32 = 8u32;
const SAMPLE_POLYAREA_JUMP4: u32 = 9u32;
const SAMPLE_POLYAREA_JUMP5: u32 = 10u32;
const DT_STRAIGHTPATH_END: u32 = 2u32;
const TOOLMODE_PATHFIND_SLICED: u32 = 2u32;
const TOOLMODE_PATHFIND_STRAIGHT: u32 = 1u32;
const TOOLMODE_RAYCAST: u32 = 3u32;
const TOOLMODE_DISTANCE_TO_WALL: u32 = 4u32;
const TOOLMODE_FIND_POLYS_IN_CIRCLE: u32 = 5u32;
const TOOLMODE_FIND_POLYS_IN_SHAPE: u32 = 6u32;
const TOOLMODE_FIND_LOCAL_NEIGHBOURHOOD: u32 = 7u32;

// inRange
pub(crate) unsafe extern "C" fn in_range(v1: Ptr, v2: Ptr, r: f32, h: f32) -> bool {
    unsafe {
        let dx: f32 = *v2.cast::<f32>() - *v1.cast::<f32>();
        let dy: f32 = *v2.wrapping_add(4).cast::<f32>() - *v1.wrapping_add(4).cast::<f32>();
        let dz: f32 = *v2.wrapping_add(8).cast::<f32>() - *v1.wrapping_add(8).cast::<f32>();
        (((dx * dx) + (dz * dz)) < (r * r)) && (f32::abs(dy) < h)
    }
}

// fixupCorridor
pub(crate) unsafe extern "C" fn fixup_corridor(
    path: Ptr,
    npath: i32,
    max_path: i32,
    visited: Ptr,
    nvisited: i32,
) -> i32 {
    unsafe {
        let mut furthest_path: i32 = 1i32.wrapping_neg();
        let mut furthest_visited: i32 = 1i32.wrapping_neg();
        // Find furthest common polygon.
        {
            let mut i: i32 = npath.wrapping_sub(1i32);
            'cycle_1: while i >= 0i32 {
                {
                    let mut found: bool = false;
                    {
                        let mut j: i32 = nvisited.wrapping_sub(1i32);
                        while j >= 0i32 {
                            {
                                if *(array_element::<4>(path, i as isize)).cast::<u32>()
                                    == *(array_element::<4>(visited, j as isize)).cast::<u32>()
                                {
                                    furthest_path = i;
                                    furthest_visited = j;
                                    found = true;
                                }
                            }
                            j = j.wrapping_sub(1i32);
                        }
                    }
                    if found {
                        break 'cycle_1;
                    }
                }
                i = i.wrapping_sub(1i32);
            }
        }
        // If no intersection found just return current path.
        if (furthest_path == 1i32.wrapping_neg()) || (furthest_visited == 1i32.wrapping_neg()) {
            return npath;
        }
        // Adjust beginning of the buffer to include the visited.
        let req: i32 = nvisited.wrapping_sub(furthest_visited);
        let orig: i32 = i32::min(furthest_path.wrapping_add(1i32), npath);
        let mut size: i32 = i32::max(0i32, npath.wrapping_sub(orig));
        if req.wrapping_add(size) > max_path {
            size = max_path.wrapping_sub(req);
        }
        if size != 0i32 {
            ffi::memmove(
                path.wrapping_offset((req as isize) * 4),
                path.wrapping_offset((orig as isize) * 4),
                (size as u64).wrapping_mul(4u64),
            );
        }
        // Store visited
        {
            let mut i_2: i32 = 0i32;
            while i_2 < req {
                {
                    *(array_element::<4>(path, i_2 as isize)).cast::<u32>() = *(array_element::<4>(
                        visited,
                        nvisited.wrapping_sub(1i32).wrapping_sub(i_2) as isize,
                    ))
                    .cast::<u32>();
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        req.wrapping_add(size)
    }
}

// getSteerTarget
pub(crate) unsafe extern "C" fn get_steer_target(
    nav_query: Ptr,
    start_pos: Ptr,
    end_pos: Ptr,
    min_target_dist: f32,
    path: Ptr,
    path_size: i32,
    steer_pos: Ptr,
    steer_pos_flag: Ptr,
    steer_pos_ref: Ptr,
    out_points: Ptr,
    out_point_count: Ptr,
) -> bool {
    unsafe {
        // Find steer target.
        let max_steer_points: i32 = 3i32;
        let steer_path_storage = std::pin::pin!(Storage::<36>::new(None));
        let steer_path = steer_path_storage.zeroed();
        let steer_path_flags_storage = std::pin::pin!(Storage::<3>::new(None));
        let steer_path_flags = steer_path_flags_storage.zeroed();
        let steer_path_polys_storage = std::pin::pin!(Storage::<12>::new(None));
        let steer_path_polys = steer_path_polys_storage.zeroed();
        let mut nsteer_path: i32 = 0i32;
        query::straight(
            &*nav_query.cast(),
            &*start_pos.cast(),
            &*end_pos.cast(),
            path.cast(),
            path_size,
            steer_path.cast(),
            steer_path_flags,
            steer_path_polys.cast(),
            &mut nsteer_path,
            max_steer_points,
        );
        if !(nsteer_path != 0i32) {
            return false;
        }
        if !out_points.is_null() && !out_point_count.is_null() {
            *out_point_count.cast::<i32>() = nsteer_path;
            {
                let mut i: i32 = 0i32;
                while i < nsteer_path {
                    {
                        ffi::dt_vcopy(
                            array_element::<4>(out_points, i.wrapping_mul(3i32) as isize),
                            array_element::<4>(steer_path, i.wrapping_mul(3i32) as isize),
                        );
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        // Find vertex far enough to steer to.
        let mut ns: i32 = 0i32;
        'cycle_2: while ns < nsteer_path {
            // Stop at Off-Mesh link or when point is further than slop away.
            if (((*(array_element::<1>(steer_path_flags, ns as isize)).cast::<u8>() as i32)
                & (DT_STRAIGHTPATH_OFFMESH_CONNECTION as i32))
                != 0i32)
                || !(ffi::in_range(
                    array_element::<4>(steer_path, ns.wrapping_mul(3i32) as isize),
                    start_pos,
                    min_target_dist,
                    1000.0f32,
                ))
            {
                break 'cycle_2;
            }
            ns = ns.wrapping_add(1i32);
        }
        // Failed to find good point to steer to.
        if ns >= nsteer_path {
            return false;
        }
        ffi::dt_vcopy(
            steer_pos,
            array_element::<4>(steer_path, ns.wrapping_mul(3i32) as isize),
        );
        *steer_pos.wrapping_add(4).cast::<f32>() = *start_pos.wrapping_add(4).cast::<f32>();
        *steer_pos_flag.cast::<u8>() =
            *(array_element::<1>(steer_path_flags, ns as isize)).cast::<u8>();
        *steer_pos_ref.cast::<u32>() =
            *(array_element::<4>(steer_path_polys, ns as isize)).cast::<u32>();
        true
    }
}

// TileMeshTesterTool::init
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_init(this: Ptr, sample: Ptr) {
    unsafe {
        *this.add(TILE_MESH_TESTER_TOOL_M_SAMPLE).cast::<Ptr>() = sample;
        *this.add(TILE_MESH_TESTER_TOOL_M_NAV_MESH).cast::<Ptr>() =
            ffi::sample_get_nav_mesh(sample);
        *this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>() =
            ffi::sample_get_nav_mesh_query(sample);
        ffi::tile_mesh_tester_tool_recalc(this);
        if !(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).is_null() {
            // Change costs.
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_GROUND as i32,
                1.0f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_WATER as i32,
                10.0f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_ROAD as i32,
                1.0f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_DOOR as i32,
                1.0f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_GRASS as i32,
                2.0f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_JUMP1 as i32,
                1.5f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_JUMP2 as i32,
                1.5f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_JUMP3 as i32,
                1.5f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_JUMP4 as i32,
                1.5f32,
            );
            ffi::dt_query_filter_set_area_cost(
                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                SAMPLE_POLYAREA_JUMP5 as i32,
                1.5f32,
            );
        }
        *this
            .add(TILE_MESH_TESTER_TOOL_M_NEIGHBOURHOOD_RADIUS)
            .cast::<f32>() = ffi::sample_get_agent_radius(sample) * 20.0f32;
        *this
            .add(TILE_MESH_TESTER_TOOL_M_RANDOM_RADIUS)
            .cast::<f32>() = ffi::sample_get_agent_radius(sample) * 30.0f32;
    }
}

// TileMeshTesterTool::handleMenu
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_handle_menu(_this: Ptr) {
    {}
}

// TileMeshTesterTool::handleClick
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_handle_click(
    this: Ptr,
    _n: Ptr,
    p: Ptr,
    shift: bool,
) {
    unsafe {
        if shift {
            *this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>() = true;
            ffi::dt_vcopy(this.add(TILE_MESH_TESTER_TOOL_M_SPOS), p);
        } else {
            *this.add(TILE_MESH_TESTER_TOOL_M_EPOS_SET).cast::<bool>() = true;
            ffi::dt_vcopy(this.add(TILE_MESH_TESTER_TOOL_M_EPOS), p);
        }
        ffi::tile_mesh_tester_tool_recalc(this);
    }
}

// TileMeshTesterTool::handleStep
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_handle_step(_this: Ptr) {
    {}
}

// TileMeshTesterTool::handleToggle
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_handle_toggle(this: Ptr) {
    unsafe {
        // TODO: merge separate to a path iterator. Use same code in recalc() too.
        if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>() as i32)
            != (TOOLMODE_PATHFIND_FOLLOW as i32)
        {
            return;
        }
        if ((!(*this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>())
            || !(*this.add(TILE_MESH_TESTER_TOOL_M_EPOS_SET).cast::<bool>()))
            || !(*this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>() != 0u32))
            || !(*this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>() != 0u32)
        {
            return;
        }
        let step_size: f32 = 0.5f32;
        let slop: f32 = 0.01_f32;
        if *this
            .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_NUM)
            .cast::<i32>()
            == 0i32
        {
            query::path(
                &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                &mut *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast(),
                256i32,
            );
            *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() = 0i32;
            *this
                .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                .cast::<i32>() = *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>();
            if *this
                .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                .cast::<i32>()
                != 0i32
            {
                ffi::memcpy(
                    this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS),
                    this.add(TILE_MESH_TESTER_TOOL_M_POLYS),
                    4u64.wrapping_mul(
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                            .cast::<i32>() as u64,
                    ),
                );
            }
            if *this
                .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                .cast::<i32>()
                != 0i32
            {
                query::boundary(
                    &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                    *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                    this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                    this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS).cast(),
                );
                query::boundary(
                    &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                    *(array_element::<4>(
                        this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS),
                        (*this
                            .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                            .cast::<i32>())
                        .wrapping_sub(1i32) as isize,
                    ))
                    .cast::<u32>(),
                    this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                    this.add(TILE_MESH_TESTER_TOOL_M_TARGET_POS).cast(),
                );
                *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() = 0i32;
                ffi::dt_vcopy(
                    array_element::<4>(
                        this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                        (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>())
                            .wrapping_mul(3i32) as isize,
                    ),
                    this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
                );
                {
                    let place = this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
            }
        }
        ffi::dt_vcopy(
            this.add(TILE_MESH_TESTER_TOOL_M_PREV_ITER_POS),
            this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
        );
        {
            let place = this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_NUM);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        if !(*this
            .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
            .cast::<i32>()
            != 0i32)
        {
            return;
        }
        if *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() >= 2048i32 {
            return;
        }
        // Find location to steer towards.
        let steer_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let steer_pos = steer_pos_storage.zeroed();
        let mut steer_pos_flag: u8 = 0u8;
        let mut steer_pos_ref: u32 = 0u32;
        if !(ffi::get_steer_target(
            *this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>(),
            this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
            this.add(TILE_MESH_TESTER_TOOL_M_TARGET_POS),
            slop,
            this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS),
            *this
                .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                .cast::<i32>(),
            steer_pos,
            (&raw mut steer_pos_flag).cast::<u8>(),
            (&raw mut steer_pos_ref).cast::<u8>(),
            this.add(TILE_MESH_TESTER_TOOL_M_STEER_POINTS),
            this.add(TILE_MESH_TESTER_TOOL_M_STEER_POINT_COUNT),
        )) {
            return;
        }
        ffi::dt_vcopy(this.add(TILE_MESH_TESTER_TOOL_M_STEER_POS), steer_pos);
        let end_of_path: bool = ((steer_pos_flag as i32) & (DT_STRAIGHTPATH_END as i32)) != 0i32;
        let off_mesh_connection: bool =
            ((steer_pos_flag as i32) & (DT_STRAIGHTPATH_OFFMESH_CONNECTION as i32)) != 0i32;
        // Find movement delta.
        let delta_storage = std::pin::pin!(Storage::<12>::new(None));
        let delta = delta_storage.zeroed();
        let mut len: f32 = 0.0f32;
        ffi::dt_vsub(delta, steer_pos, this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS));
        len = f32::sqrt(ffi::dt_vdot(delta, delta));
        // If the steer target is end of path or off-mesh link, do not move past the location.
        if (end_of_path || off_mesh_connection) && (len < step_size) {
            len = 1_f32;
        } else {
            len = step_size / len;
        }
        let move_tgt_storage = std::pin::pin!(Storage::<12>::new(None));
        let move_tgt = move_tgt_storage.zeroed();
        ffi::dt_vmad(
            move_tgt,
            this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
            delta,
            len,
        );
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.zeroed();
        let visited_storage = std::pin::pin!(Storage::<64>::new(None));
        let visited = visited_storage.zeroed();
        let mut nvisited: i32 = 0i32;
        query::along_surface(
            &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
            *this
                .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS)
                .cast::<u32>(),
            this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS).cast(),
            move_tgt.cast(),
            &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
            result_2.cast(),
            visited.cast(),
            &mut nvisited,
            16i32,
        );
        *this
            .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
            .cast::<i32>() = ffi::fixup_corridor(
            this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS),
            *this
                .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                .cast::<i32>(),
            256i32,
            visited,
            nvisited,
        );
        let mut h: f32 = 0i32 as f32;
        query::height(
            &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
            *this
                .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS)
                .cast::<u32>(),
            &*result_2.cast(),
            &mut h,
        );
        *result_2.wrapping_add(4).cast::<f32>() = h;
        ffi::dt_vcopy(this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS), result_2);
        // Handle end of path and off-mesh links when close enough.
        if end_of_path
            && ffi::in_range(
                this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
                steer_pos,
                slop,
                1.0f32,
            )
        {
            // Reached end of path.
            ffi::dt_vcopy(
                this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
                this.add(TILE_MESH_TESTER_TOOL_M_TARGET_POS),
            );
            if *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() < 2048i32 {
                ffi::dt_vcopy(
                    array_element::<4>(
                        this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                        (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>())
                            .wrapping_mul(3i32) as isize,
                    ),
                    this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
                );
                {
                    let place = this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
            }
            return;
        } else {
            if off_mesh_connection
                && ffi::in_range(
                    this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
                    steer_pos,
                    slop,
                    1.0f32,
                )
            {
                // Reached off-mesh connection.
                let start_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                let start_pos = start_pos_storage.zeroed();
                let end_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                let end_pos = end_pos_storage.zeroed();
                // Advance the path up to and over the off-mesh connection.
                let mut prev_ref: u32 = 0i32 as u32;
                let mut poly_ref: u32 = *this
                    .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS)
                    .cast::<u32>();
                let mut npos: i32 = 0i32;
                while (npos
                    < *this
                        .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                        .cast::<i32>())
                    && (poly_ref != steer_pos_ref)
                {
                    prev_ref = poly_ref;
                    poly_ref = *(array_element::<4>(
                        this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS),
                        npos as isize,
                    ))
                    .cast::<u32>();
                    npos = npos.wrapping_add(1i32);
                }
                {
                    let mut i: i32 = npos;
                    while i < *this
                        .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT)
                        .cast::<i32>()
                    {
                        {
                            *(array_element::<4>(
                                this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS),
                                i.wrapping_sub(npos) as isize,
                            ))
                            .cast::<u32>() = *(array_element::<4>(
                                this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS),
                                i as isize,
                            ))
                            .cast::<u32>();
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                {
                    let place = this.add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(npos);
                };
                // Handle the connection.
                let status: u32 = query::endpoints(
                    (*this.add(TILE_MESH_TESTER_TOOL_M_NAV_MESH).cast::<Ptr>()).cast(),
                    prev_ref,
                    poly_ref,
                    &mut *start_pos.cast(),
                    &mut *end_pos.cast(),
                );
                if crate::ai::succeeded(status) {
                    if *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() < 2048i32 {
                        ffi::dt_vcopy(
                            array_element::<4>(
                                this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                                (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>())
                                    .wrapping_mul(3i32) as isize,
                            ),
                            start_pos,
                        );
                        {
                            let place = this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                        };
                        // Hack to make the dotted path not visible during off-mesh connection.
                        if (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() & 1i32)
                            != 0i32
                        {
                            ffi::dt_vcopy(
                                array_element::<4>(
                                    this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                                    (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>())
                                        .wrapping_mul(3i32)
                                        as isize,
                                ),
                                start_pos,
                            );
                            {
                                let place = this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                    }
                    // Move position at the other side of the off-mesh link.
                    ffi::dt_vcopy(this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS), end_pos);
                    let mut eh: f32 = 0.0f32;
                    query::height(
                        &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS)
                            .cast::<u32>(),
                        &*this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS).cast(),
                        &mut eh,
                    );
                    *this
                        .add(TILE_MESH_TESTER_TOOL_M_ITER_POS)
                        .wrapping_add(4)
                        .cast::<f32>() = eh;
                }
            }
        }
        // Store results.
        if *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() < 2048i32 {
            ffi::dt_vcopy(
                array_element::<4>(
                    this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                    (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>())
                        .wrapping_mul(3i32) as isize,
                ),
                this.add(TILE_MESH_TESTER_TOOL_M_ITER_POS),
            );
            {
                let place = this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
    }
}

// TileMeshTesterTool::handleUpdate
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_handle_update(this: Ptr, _n: f32) {
    unsafe {
        if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>() as i32)
            == (TOOLMODE_PATHFIND_SLICED as i32)
        {
            if crate::ai::in_progress(
                *this
                    .add(TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS)
                    .cast::<u32>(),
            ) {
                *this
                    .add(TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS)
                    .cast::<u32>() = query::advance(
                    &mut *(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                    1i32,
                    None,
                );
            }
            if crate::ai::succeeded(
                *this
                    .add(TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS)
                    .cast::<u32>(),
            ) {
                query::finish(
                    &mut *(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                    this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                    &mut *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast(),
                    256i32,
                );
                *this
                    .add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH)
                    .cast::<i32>() = 0i32;
                if *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() != 0i32 {
                    // In case of partial path, make sure the end point is clamped to the last polygon.
                    let epos_storage = std::pin::pin!(Storage::<12>::new(None));
                    let epos = epos_storage.zeroed();
                    let mut is_on_poly: bool = false;
                    ffi::dt_vcopy(epos, this.add(TILE_MESH_TESTER_TOOL_M_EPOS));
                    if *(array_element::<4>(
                        this.add(TILE_MESH_TESTER_TOOL_M_POLYS),
                        (*this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>()).wrapping_sub(1i32)
                            as isize,
                    ))
                    .cast::<u32>()
                        != *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>()
                    {
                        query::closest(
                            &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                            *(array_element::<4>(
                                this.add(TILE_MESH_TESTER_TOOL_M_POLYS),
                                (*this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>())
                                    .wrapping_sub(1i32) as isize,
                            ))
                            .cast::<u32>(),
                            this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                            epos.cast(),
                            Some(&mut is_on_poly),
                        );
                    }
                    query::straight(
                        &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                        &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                        &*epos.cast(),
                        this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                        *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>(),
                        this.add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH).cast(),
                        this.add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_FLAGS),
                        this.add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_POLYS).cast(),
                        &mut *this.add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH).cast(),
                        256i32,
                    );
                }
                *this
                    .add(TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS)
                    .cast::<u32>() = 2147483648u32;
            }
        }
    }
}

// TileMeshTesterTool::reset
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_reset(this: Ptr) {
    unsafe {
        *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>() = 0i32 as u32;
        *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>() = 0i32 as u32;
        *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() = 0i32;
        *this
            .add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH)
            .cast::<i32>() = 0i32;
        *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() = 0i32;
        ffi::memset(this.add(TILE_MESH_TESTER_TOOL_M_HIT_POS), 0i32, 12u64);
        ffi::memset(this.add(TILE_MESH_TESTER_TOOL_M_HIT_NORMAL), 0i32, 12u64);
        *this
            .add(TILE_MESH_TESTER_TOOL_M_DISTANCE_TO_WALL)
            .cast::<f32>() = 0i32 as f32;
    }
}

// TileMeshTesterTool::recalc
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_recalc(this: Ptr) {
    unsafe {
        if (*this.add(TILE_MESH_TESTER_TOOL_M_NAV_MESH).cast::<Ptr>()).is_null() {
            return;
        }
        if *this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>() {
            query::nearest(
                &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_POLY_PICK_EXT).cast(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                &mut *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast(),
                None,
            );
        } else {
            *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>() = 0i32 as u32;
        }
        if *this.add(TILE_MESH_TESTER_TOOL_M_EPOS_SET).cast::<bool>() {
            query::nearest(
                &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_POLY_PICK_EXT).cast(),
                &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                &mut *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast(),
                None,
            );
        } else {
            *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>() = 0i32 as u32;
        }
        *this
            .add(TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS)
            .cast::<u32>() = 2147483648u32;
        if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>() as i32)
            == (TOOLMODE_PATHFIND_FOLLOW as i32)
        {
            *this
                .add(TILE_MESH_TESTER_TOOL_M_PATH_ITER_NUM)
                .cast::<i32>() = 0i32;
            if ((*this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>()
                && *this.add(TILE_MESH_TESTER_TOOL_M_EPOS_SET).cast::<bool>())
                && (*this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>() != 0u32))
                && (*this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>() != 0u32)
            {
                ffi::printf(
                    c_text(c"pi  %f %f %f  %f %f %f  0x%x 0x%x\x0a"),
                    *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>() as f64,
                    *this
                        .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                        .wrapping_add(4)
                        .cast::<f32>() as f64,
                    *this
                        .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                        .wrapping_add(8)
                        .cast::<f32>() as f64,
                    *this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast::<f32>() as f64,
                    *this
                        .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                        .wrapping_add(4)
                        .cast::<f32>() as f64,
                    *this
                        .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                        .wrapping_add(8)
                        .cast::<f32>() as f64,
                    ffi::dt_query_filter_get_include_flags(this.add(TILE_MESH_TESTER_TOOL_M_FILTER))
                        as i32,
                    ffi::dt_query_filter_get_exclude_flags(this.add(TILE_MESH_TESTER_TOOL_M_FILTER))
                        as i32,
                );
                query::path(
                    &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                    *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                    *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>(),
                    &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                    &*this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                    &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                    this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                    &mut *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast(),
                    256i32,
                );
                *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() = 0i32;
                if *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() != 0i32 {
                    // Iterate over the path to find smooth path on the detail mesh surface.
                    let polys_storage = std::pin::pin!(Storage::<1024>::new(None));
                    let polys = polys_storage.zeroed();
                    ffi::memcpy(
                        polys,
                        this.add(TILE_MESH_TESTER_TOOL_M_POLYS),
                        4u64.wrapping_mul(
                            *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() as u64
                        ),
                    );
                    let mut npolys: i32 = *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>();
                    let iter_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                    let iter_pos = iter_pos_storage.zeroed();
                    let target_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                    let target_pos = target_pos_storage.zeroed();
                    query::boundary(
                        &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                        *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                        this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                        iter_pos.cast(),
                    );
                    query::boundary(
                        &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                        *(array_element::<4>(polys, npolys.wrapping_sub(1i32) as isize))
                            .cast::<u32>(),
                        this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                        target_pos.cast(),
                    );
                    let step_size: f32 = 0.5f32;
                    let slop: f32 = 0.01_f32;
                    *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() = 0i32;
                    ffi::dt_vcopy(
                        array_element::<4>(
                            this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                            (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>())
                                .wrapping_mul(3i32) as isize,
                        ),
                        iter_pos,
                    );
                    {
                        let place = this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    };
                    // Move towards target a small advancement at a time until target reached or
                    // when ran out of memory to store the path.
                    'cycle_1: while (npolys != 0i32)
                        && (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() < 2048i32)
                    {
                        // Find location to steer towards.
                        let steer_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let steer_pos = steer_pos_storage.zeroed();
                        let mut steer_pos_flag: u8 = 0u8;
                        let mut steer_pos_ref: u32 = 0u32;
                        if !(ffi::get_steer_target_2(
                            *this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>(),
                            iter_pos,
                            target_pos,
                            slop,
                            polys,
                            npolys,
                            steer_pos,
                            (&raw mut steer_pos_flag).cast::<u8>(),
                            (&raw mut steer_pos_ref).cast::<u8>(),
                        )) {
                            break 'cycle_1;
                        }
                        let end_of_path: bool =
                            ((steer_pos_flag as i32) & (DT_STRAIGHTPATH_END as i32)) != 0i32;
                        let off_mesh_connection: bool = ((steer_pos_flag as i32)
                            & (DT_STRAIGHTPATH_OFFMESH_CONNECTION as i32))
                            != 0i32;
                        // Find movement delta.
                        let delta_storage = std::pin::pin!(Storage::<12>::new(None));
                        let delta = delta_storage.zeroed();
                        let mut len: f32 = 0.0f32;
                        ffi::dt_vsub(delta, steer_pos, iter_pos);
                        len = f32::sqrt(ffi::dt_vdot(delta, delta));
                        // If the steer target is end of path or off-mesh link, do not move past the location.
                        if (end_of_path || off_mesh_connection) && (len < step_size) {
                            len = 1_f32;
                        } else {
                            len = step_size / len;
                        }
                        let move_tgt_storage = std::pin::pin!(Storage::<12>::new(None));
                        let move_tgt = move_tgt_storage.zeroed();
                        ffi::dt_vmad(move_tgt, iter_pos, delta, len);
                        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
                        let result_2 = result_2_storage.zeroed();
                        let visited_storage = std::pin::pin!(Storage::<64>::new(None));
                        let visited = visited_storage.zeroed();
                        let mut nvisited: i32 = 0i32;
                        query::along_surface(
                            &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                            *polys.cast::<u32>(),
                            iter_pos.cast(),
                            move_tgt.cast(),
                            &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                            result_2.cast(),
                            visited.cast(),
                            &mut nvisited,
                            16i32,
                        );
                        npolys = ffi::fixup_corridor(polys, npolys, 256i32, visited, nvisited);
                        let mut h: f32 = 0i32 as f32;
                        query::height(
                            &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                            *polys.cast::<u32>(),
                            &*result_2.cast(),
                            &mut h,
                        );
                        *result_2.wrapping_add(4).cast::<f32>() = h;
                        ffi::dt_vcopy(iter_pos, result_2);
                        // Handle end of path and off-mesh links when close enough.
                        if end_of_path && ffi::in_range(iter_pos, steer_pos, slop, 1.0f32) {
                            // Reached end of path.
                            ffi::dt_vcopy(iter_pos, target_pos);
                            if *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>()
                                < 2048i32
                            {
                                ffi::dt_vcopy(
                                    array_element::<4>(
                                        this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                                        (*this
                                            .add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH)
                                            .cast::<i32>())
                                        .wrapping_mul(3i32)
                                            as isize,
                                    ),
                                    iter_pos,
                                );
                                {
                                    let place = this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                };
                            }
                            break 'cycle_1;
                        } else {
                            if off_mesh_connection
                                && ffi::in_range(iter_pos, steer_pos, slop, 1.0f32)
                            {
                                // Reached off-mesh connection.
                                let start_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                                let start_pos = start_pos_storage.zeroed();
                                let end_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                                let end_pos = end_pos_storage.zeroed();
                                // Advance the path up to and over the off-mesh connection.
                                let mut prev_ref: u32 = 0i32 as u32;
                                let mut poly_ref: u32 = *polys.cast::<u32>();
                                let mut npos: i32 = 0i32;
                                while (npos < npolys) && (poly_ref != steer_pos_ref) {
                                    prev_ref = poly_ref;
                                    poly_ref =
                                        *(array_element::<4>(polys, npos as isize)).cast::<u32>();
                                    npos = npos.wrapping_add(1i32);
                                }
                                {
                                    let mut i: i32 = npos;
                                    while i < npolys {
                                        {
                                            *(array_element::<4>(
                                                polys,
                                                i.wrapping_sub(npos) as isize,
                                            ))
                                            .cast::<u32>() =
                                                *(array_element::<4>(polys, i as isize))
                                                    .cast::<u32>();
                                        }
                                        i = i.wrapping_add(1i32);
                                    }
                                }
                                npolys = npolys.wrapping_sub(npos);
                                // Handle the connection.
                                let status: u32 = query::endpoints(
                                    (*this.add(TILE_MESH_TESTER_TOOL_M_NAV_MESH).cast::<Ptr>())
                                        .cast(),
                                    prev_ref,
                                    poly_ref,
                                    &mut *start_pos.cast(),
                                    &mut *end_pos.cast(),
                                );
                                if crate::ai::succeeded(status) {
                                    if *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>()
                                        < 2048i32
                                    {
                                        ffi::dt_vcopy(
                                            array_element::<4>(
                                                this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                                                (*this
                                                    .add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH)
                                                    .cast::<i32>())
                                                .wrapping_mul(3i32)
                                                    as isize,
                                            ),
                                            start_pos,
                                        );
                                        {
                                            let place =
                                                this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                                            *place.cast::<i32>() =
                                                (*place.cast::<i32>()).wrapping_add(1i32);
                                        };
                                        // Hack to make the dotted path not visible during off-mesh connection.
                                        if (*this
                                            .add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH)
                                            .cast::<i32>()
                                            & 1i32)
                                            != 0i32
                                        {
                                            ffi::dt_vcopy(
                                                array_element::<4>(
                                                    this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                                                    (*this
                                                        .add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH)
                                                        .cast::<i32>())
                                                    .wrapping_mul(3i32)
                                                        as isize,
                                                ),
                                                start_pos,
                                            );
                                            {
                                                let place =
                                                    this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                                                *place.cast::<i32>() =
                                                    (*place.cast::<i32>()).wrapping_add(1i32);
                                            };
                                        }
                                    }
                                    // Move position at the other side of the off-mesh link.
                                    ffi::dt_vcopy(iter_pos, end_pos);
                                    let mut eh: f32 = 0.0f32;
                                    query::height(
                                        &*(*this
                                            .add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY)
                                            .cast::<Ptr>())
                                        .cast(),
                                        *polys.cast::<u32>(),
                                        &*iter_pos.cast(),
                                        &mut eh,
                                    );
                                    *iter_pos.wrapping_add(4).cast::<f32>() = eh;
                                }
                            }
                        }
                        // Store results.
                        if *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() < 2048i32 {
                            ffi::dt_vcopy(
                                array_element::<4>(
                                    this.add(TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH),
                                    (*this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>())
                                        .wrapping_mul(3i32)
                                        as isize,
                                ),
                                iter_pos,
                            );
                            {
                                let place = this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                    }
                }
            } else {
                *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() = 0i32;
                *this.add(TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH).cast::<i32>() = 0i32;
            }
        } else {
            if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>() as i32)
                == (TOOLMODE_PATHFIND_STRAIGHT as i32)
            {
                if ((*this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>()
                    && *this.add(TILE_MESH_TESTER_TOOL_M_EPOS_SET).cast::<bool>())
                    && (*this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>() != 0u32))
                    && (*this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>() != 0u32)
                {
                    ffi::printf(
                        c_text(c"ps  %f %f %f  %f %f %f  0x%x 0x%x\x0a"),
                        *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>() as f64,
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                            .wrapping_add(4)
                            .cast::<f32>() as f64,
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                            .wrapping_add(8)
                            .cast::<f32>() as f64,
                        *this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast::<f32>() as f64,
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                            .wrapping_add(4)
                            .cast::<f32>() as f64,
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                            .wrapping_add(8)
                            .cast::<f32>() as f64,
                        ffi::dt_query_filter_get_include_flags(
                            this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                        ) as i32,
                        ffi::dt_query_filter_get_exclude_flags(
                            this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                        ) as i32,
                    );
                    query::path(
                        &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                        *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                        *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>(),
                        &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                        &*this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                        &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                        this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                        &mut *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast(),
                        256i32,
                    );
                    *this
                        .add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH)
                        .cast::<i32>() = 0i32;
                    if *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() != 0i32 {
                        // In case of partial path, make sure the end point is clamped to the last polygon.
                        let epos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let epos = epos_storage.zeroed();
                        ffi::dt_vcopy(epos, this.add(TILE_MESH_TESTER_TOOL_M_EPOS));
                        let mut is_on_poly: bool = false;
                        if *(array_element::<4>(
                            this.add(TILE_MESH_TESTER_TOOL_M_POLYS),
                            (*this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>())
                                .wrapping_sub(1i32) as isize,
                        ))
                        .cast::<u32>()
                            != *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>()
                        {
                            query::closest(
                                &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>())
                                    .cast(),
                                *(array_element::<4>(
                                    this.add(TILE_MESH_TESTER_TOOL_M_POLYS),
                                    (*this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>())
                                        .wrapping_sub(1i32)
                                        as isize,
                                ))
                                .cast::<u32>(),
                                this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                                epos.cast(),
                                Some(&mut is_on_poly),
                            );
                        }
                        query::straight(
                            &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(),
                            &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                            &*epos.cast(),
                            this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                            *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>(),
                            this.add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH).cast(),
                            this.add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_FLAGS),
                            this.add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_POLYS).cast(),
                            &mut *this.add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH).cast(),
                            256i32,
                        );
                    }
                } else {
                    *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() = 0i32;
                    *this
                        .add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH)
                        .cast::<i32>() = 0i32;
                }
            } else {
                if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>() as i32)
                    == (TOOLMODE_PATHFIND_SLICED as i32)
                {
                    if ((*this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>()
                        && *this.add(TILE_MESH_TESTER_TOOL_M_EPOS_SET).cast::<bool>())
                        && (*this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>() != 0u32))
                        && (*this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>() != 0u32)
                    {
                        ffi::printf(
                            c_text(c"ps  %f %f %f  %f %f %f  0x%x 0x%x\x0a"),
                            *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>() as f64,
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                .wrapping_add(4)
                                .cast::<f32>() as f64,
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                .wrapping_add(8)
                                .cast::<f32>() as f64,
                            *this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast::<f32>() as f64,
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                .wrapping_add(4)
                                .cast::<f32>() as f64,
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                .wrapping_add(8)
                                .cast::<f32>() as f64,
                            ffi::dt_query_filter_get_include_flags(
                                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                            ) as i32,
                            ffi::dt_query_filter_get_exclude_flags(
                                this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                            ) as i32,
                        );
                        *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() = 0i32;
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH)
                            .cast::<i32>() = 0i32;
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS)
                            .cast::<u32>() = query::start(
                            &mut *(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>())
                                .cast(),
                            *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                            *this.add(TILE_MESH_TESTER_TOOL_M_END_REF).cast::<u32>(),
                            &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                            &*this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                            &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                        );
                    } else {
                        *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() = 0i32;
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH)
                            .cast::<i32>() = 0i32;
                    }
                } else {
                    if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>() as i32)
                        == (TOOLMODE_RAYCAST as i32)
                    {
                        *this
                            .add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH)
                            .cast::<i32>() = 0i32;
                        if (*this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>()
                            && *this.add(TILE_MESH_TESTER_TOOL_M_EPOS_SET).cast::<bool>())
                            && (*this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>() != 0u32)
                        {
                            ffi::printf(
                                c_text(c"rc  %f %f %f  %f %f %f  0x%x 0x%x\x0a"),
                                *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>() as f64,
                                *this
                                    .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                    .wrapping_add(4)
                                    .cast::<f32>() as f64,
                                *this
                                    .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                    .wrapping_add(8)
                                    .cast::<f32>() as f64,
                                *this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast::<f32>() as f64,
                                *this
                                    .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                    .wrapping_add(4)
                                    .cast::<f32>() as f64,
                                *this
                                    .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                    .wrapping_add(8)
                                    .cast::<f32>() as f64,
                                ffi::dt_query_filter_get_include_flags(
                                    this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                                ) as i32,
                                ffi::dt_query_filter_get_exclude_flags(
                                    this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                                ) as i32,
                            );
                            let mut t: f32 = 0i32 as f32;
                            *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() = 0i32;
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH)
                                .cast::<i32>() = 2i32;
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH)
                                .cast::<f32>() =
                                *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>();
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH)
                                .wrapping_add(4)
                                .cast::<f32>() = *this
                                .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                .wrapping_add(4)
                                .cast::<f32>();
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH)
                                .wrapping_add(8)
                                .cast::<f32>() = *this
                                .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                .wrapping_add(8)
                                .cast::<f32>();
                            query::ray(
                                &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>())
                                    .cast(),
                                *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                                &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                                &*this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast(),
                                &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                                &mut t,
                                &mut *this.add(TILE_MESH_TESTER_TOOL_M_HIT_NORMAL).cast(),
                                this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                                &mut *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast(),
                                256i32,
                            );
                            if t > 1_f32 {
                                // No hit
                                ffi::dt_vcopy(
                                    this.add(TILE_MESH_TESTER_TOOL_M_HIT_POS),
                                    this.add(TILE_MESH_TESTER_TOOL_M_EPOS),
                                );
                                *this.add(TILE_MESH_TESTER_TOOL_M_HIT_RESULT).cast::<bool>() =
                                    false;
                            } else {
                                *this.add(TILE_MESH_TESTER_TOOL_M_HIT_POS).cast::<f32>() = *this
                                    .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                    .cast::<f32>()
                                    + ((*this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast::<f32>()
                                        - *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>())
                                        * t);
                                *this
                                    .add(TILE_MESH_TESTER_TOOL_M_HIT_POS)
                                    .wrapping_add(4)
                                    .cast::<f32>() = *this
                                    .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                    .wrapping_add(4)
                                    .cast::<f32>()
                                    + ((*this
                                        .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                        .wrapping_add(4)
                                        .cast::<f32>()
                                        - *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(4)
                                            .cast::<f32>())
                                        * t);
                                *this
                                    .add(TILE_MESH_TESTER_TOOL_M_HIT_POS)
                                    .wrapping_add(8)
                                    .cast::<f32>() = *this
                                    .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                    .wrapping_add(8)
                                    .cast::<f32>()
                                    + ((*this
                                        .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                        .wrapping_add(8)
                                        .cast::<f32>()
                                        - *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(8)
                                            .cast::<f32>())
                                        * t);
                                if *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast::<i32>() != 0i32 {
                                    let mut h_2: f32 = 0i32 as f32;
                                    query::height(
                                        &*(*this
                                            .add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY)
                                            .cast::<Ptr>())
                                        .cast(),
                                        *(array_element::<4>(
                                            this.add(TILE_MESH_TESTER_TOOL_M_POLYS),
                                            (*this
                                                .add(TILE_MESH_TESTER_TOOL_M_NPOLYS)
                                                .cast::<i32>())
                                            .wrapping_sub(1i32)
                                                as isize,
                                        ))
                                        .cast::<u32>(),
                                        &*this.add(TILE_MESH_TESTER_TOOL_M_HIT_POS).cast(),
                                        &mut h_2,
                                    );
                                    *this
                                        .add(TILE_MESH_TESTER_TOOL_M_HIT_POS)
                                        .wrapping_add(4)
                                        .cast::<f32>() = h_2;
                                }
                                *this.add(TILE_MESH_TESTER_TOOL_M_HIT_RESULT).cast::<bool>() = true;
                            }
                            ffi::dt_vcopy(
                                this.add(TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH)
                                    .wrapping_add(12),
                                this.add(TILE_MESH_TESTER_TOOL_M_HIT_POS),
                            );
                        }
                    } else {
                        if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>() as i32)
                            == (TOOLMODE_DISTANCE_TO_WALL as i32)
                        {
                            *this
                                .add(TILE_MESH_TESTER_TOOL_M_DISTANCE_TO_WALL)
                                .cast::<f32>() = 0i32 as f32;
                            if *this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>()
                                && (*this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>()
                                    != 0u32)
                            {
                                ffi::printf_2(
                                    c_text(c"dw  %f %f %f  %f  0x%x 0x%x\x0a"),
                                    *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>() as f64,
                                    *this
                                        .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                        .wrapping_add(4)
                                        .cast::<f32>() as f64,
                                    *this
                                        .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                        .wrapping_add(8)
                                        .cast::<f32>() as f64,
                                    100.0f32 as f64,
                                    ffi::dt_query_filter_get_include_flags(
                                        this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                                    ) as i32,
                                    ffi::dt_query_filter_get_exclude_flags(
                                        this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                                    ) as i32,
                                );
                                *this
                                    .add(TILE_MESH_TESTER_TOOL_M_DISTANCE_TO_WALL)
                                    .cast::<f32>() = 0.0f32;
                                query::wall(
                                    &*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>())
                                        .cast(),
                                    *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                                    &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                                    100.0f32,
                                    &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                                    &mut *this.add(TILE_MESH_TESTER_TOOL_M_DISTANCE_TO_WALL).cast(),
                                    &mut *this.add(TILE_MESH_TESTER_TOOL_M_HIT_POS).cast(),
                                    &mut *this.add(TILE_MESH_TESTER_TOOL_M_HIT_NORMAL).cast(),
                                );
                            }
                        } else {
                            if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>() as i32)
                                == (TOOLMODE_FIND_POLYS_IN_CIRCLE as i32)
                            {
                                if (*this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>()
                                    && (*this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>()
                                        != 0u32))
                                    && *this.add(TILE_MESH_TESTER_TOOL_M_EPOS_SET).cast::<bool>()
                                {
                                    let dx: f32 =
                                        *this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast::<f32>()
                                            - *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>();
                                    let dz: f32 = *this
                                        .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                        .wrapping_add(8)
                                        .cast::<f32>()
                                        - *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(8)
                                            .cast::<f32>();
                                    let dist: f32 = f32::sqrt((dx * dx) + (dz * dz));
                                    ffi::printf_2(
                                        c_text(c"fpc  %f %f %f  %f  0x%x 0x%x\x0a"),
                                        *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>()
                                            as f64,
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(4)
                                            .cast::<f32>()
                                            as f64,
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(8)
                                            .cast::<f32>()
                                            as f64,
                                        dist as f64,
                                        ffi::dt_query_filter_get_include_flags(
                                            this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                                        ) as i32,
                                        ffi::dt_query_filter_get_exclude_flags(
                                            this.add(TILE_MESH_TESTER_TOOL_M_FILTER),
                                        ) as i32,
                                    );
                                    query::circle(
                                        &*(*this
                                            .add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY)
                                            .cast::<Ptr>())
                                        .cast(),
                                        *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(),
                                        &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(),
                                        dist,
                                        &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                                        this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                                        this.add(TILE_MESH_TESTER_TOOL_M_PARENT).cast(),
                                        std::ptr::null_mut(),
                                        &mut *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast(),
                                        256i32,
                                    );
                                }
                            } else {
                                if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>()
                                    as i32)
                                    == (TOOLMODE_FIND_POLYS_IN_SHAPE as i32)
                                {
                                    if (*this.add(TILE_MESH_TESTER_TOOL_M_SPOS_SET).cast::<bool>()
                                        && (*this
                                            .add(TILE_MESH_TESTER_TOOL_M_START_REF)
                                            .cast::<u32>()
                                            != 0u32))
                                        && *this
                                            .add(TILE_MESH_TESTER_TOOL_M_EPOS_SET)
                                            .cast::<bool>()
                                    {
                                        let nx: f32 = (*this
                                            .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                            .wrapping_add(8)
                                            .cast::<f32>()
                                            - *this
                                                .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                                .wrapping_add(8)
                                                .cast::<f32>())
                                            * 0.25f32;
                                        let nz: f32 = -(*this
                                            .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                            .cast::<f32>()
                                            - *this
                                                .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                                .cast::<f32>())
                                            * 0.25f32;
                                        let agent_height: f32 = if !(*this
                                            .add(TILE_MESH_TESTER_TOOL_M_SAMPLE)
                                            .cast::<Ptr>())
                                        .is_null()
                                        {
                                            ffi::sample_get_agent_height(
                                                *this
                                                    .add(TILE_MESH_TESTER_TOOL_M_SAMPLE)
                                                    .cast::<Ptr>(),
                                            )
                                        } else {
                                            0i32 as f32
                                        };
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .cast::<f32>() =
                                            *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>()
                                                + (nx * 1.2_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(4)
                                            .cast::<f32>() = *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(4)
                                            .cast::<f32>()
                                            + (agent_height / 2_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(8)
                                            .cast::<f32>() = *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(8)
                                            .cast::<f32>()
                                            + (nz * 1.2_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(12)
                                            .cast::<f32>() =
                                            *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>()
                                                - (nx * 1.3_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(16)
                                            .cast::<f32>() = *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(4)
                                            .cast::<f32>()
                                            + (agent_height / 2_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(20)
                                            .cast::<f32>() = *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS)
                                            .wrapping_add(8)
                                            .cast::<f32>()
                                            - (nz * 1.3_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(24)
                                            .cast::<f32>() =
                                            *this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast::<f32>()
                                                - (nx * 0.8_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(28)
                                            .cast::<f32>() = *this
                                            .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                            .wrapping_add(4)
                                            .cast::<f32>()
                                            + (agent_height / 2_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(32)
                                            .cast::<f32>() = *this
                                            .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                            .wrapping_add(8)
                                            .cast::<f32>()
                                            - (nz * 0.8_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(36)
                                            .cast::<f32>() =
                                            *this.add(TILE_MESH_TESTER_TOOL_M_EPOS).cast::<f32>()
                                                + nx;
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(40)
                                            .cast::<f32>() = *this
                                            .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                            .wrapping_add(4)
                                            .cast::<f32>()
                                            + (agent_height / 2_f32);
                                        *this
                                            .add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY)
                                            .wrapping_add(44)
                                            .cast::<f32>() = *this
                                            .add(TILE_MESH_TESTER_TOOL_M_EPOS)
                                            .wrapping_add(8)
                                            .cast::<f32>()
                                            + nz;
                                        ffi::printf_3(
                                            c_text(c"fpp  %f %f %f  %f %f %f  %f %f %f  %f %f %f  0x%x 0x%x\x0a"),
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(4).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(8).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(12).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(16).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(20).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(24).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(28).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(32).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(36).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(40).cast::<f32>() as f64,
                                             *this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).wrapping_add(44).cast::<f32>() as f64,
                                             ffi::dt_query_filter_get_include_flags(this.add(TILE_MESH_TESTER_TOOL_M_FILTER)) as i32,
                                             ffi::dt_query_filter_get_exclude_flags(this.add(TILE_MESH_TESTER_TOOL_M_FILTER)) as i32
                                        );
                                        query::shape(
                                            &*(*this
                                                .add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY)
                                                .cast::<Ptr>())
                                            .cast(),
                                            *this
                                                .add(TILE_MESH_TESTER_TOOL_M_START_REF)
                                                .cast::<u32>(),
                                            this.add(TILE_MESH_TESTER_TOOL_M_QUERY_POLY).cast(),
                                            4i32,
                                            &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(),
                                            this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(),
                                            this.add(TILE_MESH_TESTER_TOOL_M_PARENT).cast(),
                                            std::ptr::null_mut(),
                                            &mut *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast(),
                                            256i32,
                                        );
                                    }
                                } else {
                                    if (*this.add(TILE_MESH_TESTER_TOOL_M_TOOL_MODE).cast::<u32>()
                                        as i32)
                                        == (TOOLMODE_FIND_LOCAL_NEIGHBOURHOOD as i32)
                                    {
                                        if *this
                                            .add(TILE_MESH_TESTER_TOOL_M_SPOS_SET)
                                            .cast::<bool>()
                                            && (*this
                                                .add(TILE_MESH_TESTER_TOOL_M_START_REF)
                                                .cast::<u32>()
                                                != 0u32)
                                        {
                                            ffi::printf_2(
                                                c_text(c"fln  %f %f %f  %f  0x%x 0x%x\x0a"),
                                                 *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast::<f32>() as f64,
                                                 *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).wrapping_add(4).cast::<f32>() as f64,
                                                 *this.add(TILE_MESH_TESTER_TOOL_M_SPOS).wrapping_add(8).cast::<f32>() as f64,
                                                 *this.add(TILE_MESH_TESTER_TOOL_M_NEIGHBOURHOOD_RADIUS).cast::<f32>() as f64,
                                                 ffi::dt_query_filter_get_include_flags(this.add(TILE_MESH_TESTER_TOOL_M_FILTER)) as i32,
                                                 ffi::dt_query_filter_get_exclude_flags(this.add(TILE_MESH_TESTER_TOOL_M_FILTER)) as i32
                                            );
                                            query::local(&*(*this.add(TILE_MESH_TESTER_TOOL_M_NAV_QUERY).cast::<Ptr>()).cast(), *this.add(TILE_MESH_TESTER_TOOL_M_START_REF).cast::<u32>(), &*this.add(TILE_MESH_TESTER_TOOL_M_SPOS).cast(), *this.add(TILE_MESH_TESTER_TOOL_M_NEIGHBOURHOOD_RADIUS).cast::<f32>(), &*this.add(TILE_MESH_TESTER_TOOL_M_FILTER).cast(), this.add(TILE_MESH_TESTER_TOOL_M_POLYS).cast(), this.add(TILE_MESH_TESTER_TOOL_M_PARENT).cast(), &mut *this.add(TILE_MESH_TESTER_TOOL_M_NPOLYS).cast(), 256i32);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// TileMeshTesterTool::handleRenderOverlay
pub(crate) unsafe extern "C" fn tile_mesh_tester_tool_handle_render_overlay(
    _this: Ptr,
    _proj: Ptr,
    _model: Ptr,
    _view: Ptr,
) {
    {}
}

unsafe extern "C" fn kind(_: Ptr) -> i32 {
    4
}

crate::class::root_class!("18TileMeshTesterTool";
    kind,
    tile_mesh_tester_tool_init,
    tile_mesh_tester_tool_reset,
    tile_mesh_tester_tool_handle_menu,
    tile_mesh_tester_tool_handle_click,
    tile_mesh_tester_tool_handle_toggle,
    tile_mesh_tester_tool_handle_step,
    tile_mesh_tester_tool_handle_update,
    tile_mesh_tester_tool_handle_render_overlay);
