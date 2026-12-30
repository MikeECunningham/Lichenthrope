//! AI/tilemesh from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/tilemesh.rs"]
mod ffi;
use crate::navigation::{Navigation, OwnedMesh};
use crate::{NULL, Ptr, Storage, c_text, view};

const TILE_MESH_M_KEEP_INTER_RESULTS: usize = 8;
const TILE_MESH_M_BUILD_ALL: usize = 9;
const TILE_MESH_M_TOTAL_BUILD_TIME_MS: usize = 12;
const TILE_MESH_M_TRIAREAS: usize = 16;
const TILE_MESH_M_SOLID: usize = 24;
const TILE_MESH_M_CHF: usize = 32;
const TILE_MESH_M_CSET: usize = 40;
const TILE_MESH_M_PMESH: usize = 48;
const TILE_MESH_M_DMESH: usize = 56;
const TILE_MESH_M_MAX_TILES: usize = 260;
const TILE_MESH_M_MAX_POLYS_PER_TILE: usize = 264;
const TILE_MESH_M_TILE_SIZE: usize = 268;
const TILE_MESH_M_TILE_BUILD_TIME: usize = 300;
const TILE_MESH_M_TILE_MEM_USAGE: usize = 304;
const TILE_MESH_M_TILE_TRI_COUNT: usize = 308;
const TILE_MESH_M_USE_EXPLICIT_BOUNDERIES: usize = 312;
const TILE_MESH_M_NAV_QUERY: usize = 184;
const TILE_MESH_M_CROWD: usize = 192;
const TILE_MESH_M_NAV_MESH: usize = 176;
const TILE_MESH_M_TILE_BMIN: usize = 276;
const TILE_MESH_M_TILE_BMAX: usize = 288;
const TILE_MESH_M_REGION_MIN_SIZE: usize = 228;
const TILE_MESH_M_REGION_MERGE_SIZE: usize = 232;
const TILE_MESH_M_MONOTONE_PARTITIONING: usize = 236;
const TILE_MESH_M_EDGE_MAX_LEN: usize = 240;
const TILE_MESH_M_EDGE_MAX_ERROR: usize = 244;
const TILE_MESH_M_VERTS_PER_POLY: usize = 248;
const TILE_MESH_M_DETAIL_SAMPLE_DIST: usize = 252;
const TILE_MESH_M_DETAIL_SAMPLE_MAX_ERROR: usize = 256;
const NAV_MESH_PARAMETERS_M_CELL_SIZE: usize = 4;
const TILE_MESH_M_CELL_SIZE: usize = 204;
const NAV_MESH_PARAMETERS_M_CELL_HEIGHT: usize = 8;
const TILE_MESH_M_CELL_HEIGHT: usize = 208;
const NAV_MESH_PARAMETERS_M_AGENT_HEIGHT: usize = 12;
const TILE_MESH_M_AGENT_HEIGHT: usize = 212;
const NAV_MESH_PARAMETERS_M_AGENT_RADIUS: usize = 16;
const TILE_MESH_M_AGENT_RADIUS: usize = 216;
const NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB: usize = 20;
const TILE_MESH_M_AGENT_MAX_CLIMB: usize = 220;
const NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE: usize = 24;
const TILE_MESH_M_AGENT_MAX_SLOPE: usize = 224;
const TILE_MESH_M_GEOM: usize = 168;
const PAIR_FIRST: usize = 0;
const VEC3_ENTRIES: usize = 0;
const PAIR_SECOND: usize = 12;
const TILE_MESH_M_CFG: usize = 64;
const TILE_MESH_M_BMIN: usize = 316;
const TILE_MESH_M_BMAX: usize = 328;
const FATAL: u32 = 32u32;
const ERROR: u32 = 16u32;
const LOG_INFO: u32 = 4u32;
const SAMPLE_POLYAREA_GROUND: u32 = 1u32;
const SAMPLE_POLYAREA_GRASS: u32 = 5u32;
const SAMPLE_POLYAREA_ROAD: u32 = 3u32;
const SAMPLE_POLYFLAGS_WALK: u32 = 1u32;
const SAMPLE_POLYAREA_WATER: u32 = 2u32;
const SAMPLE_POLYFLAGS_SWIM: u32 = 2u32;
const SAMPLE_POLYAREA_DOOR: u32 = 4u32;
const SAMPLE_POLYFLAGS_DOOR: u32 = 4u32;

// TileMesh::TileMesh
pub(crate) unsafe extern "C" fn initialize_tile_mesh_tile_mesh(this: Ptr) {
    unsafe {
        this.write_bytes(0, 344);
        this.cast::<*const ()>().write(VIRTUALS);

        *this.add(TILE_MESH_M_KEEP_INTER_RESULTS).cast::<bool>() = false;
        *this.add(TILE_MESH_M_BUILD_ALL).cast::<bool>() = true;
        *this.add(TILE_MESH_M_TOTAL_BUILD_TIME_MS).cast::<f32>() = 0i32 as f32;
        *this.add(TILE_MESH_M_TRIAREAS).cast::<Ptr>() = NULL;
        *this.add(TILE_MESH_M_SOLID).cast::<Ptr>() = NULL;
        *this.add(TILE_MESH_M_CHF).cast::<Ptr>() = NULL;
        *this.add(TILE_MESH_M_CSET).cast::<Ptr>() = NULL;
        *this.add(TILE_MESH_M_PMESH).cast::<Ptr>() = NULL;
        *this.add(TILE_MESH_M_DMESH).cast::<Ptr>() = NULL;
        *this.add(TILE_MESH_M_MAX_TILES).cast::<i32>() = 0i32;
        *this.add(TILE_MESH_M_MAX_POLYS_PER_TILE).cast::<i32>() = 0i32;
        *this.add(TILE_MESH_M_TILE_SIZE).cast::<f32>() = 0i32 as f32;
        *this.add(TILE_MESH_M_TILE_BUILD_TIME).cast::<f32>() = 0i32 as f32;
        *this.add(TILE_MESH_M_TILE_MEM_USAGE).cast::<f32>() = 0i32 as f32;
        *this.add(TILE_MESH_M_TILE_TRI_COUNT).cast::<i32>() = 0i32;
        *this.add(TILE_MESH_M_USE_EXPLICIT_BOUNDERIES).cast::<bool>() = false;
        ffi::tile_mesh_reset_common_settings(this);
        this.add(TILE_MESH_M_NAV_MESH)
            .cast::<Navigation>()
            .write(Navigation::empty());
        *this.add(TILE_MESH_M_CROWD).cast::<Ptr>() = NULL; // Gameplay drives its own characters.
        ffi::memset(this.add(TILE_MESH_M_TILE_BMIN), 0i32, 12u64);
        ffi::memset(this.add(TILE_MESH_M_TILE_BMAX), 0i32, 12u64);
    }
}

// TileMesh::~TileMesh
pub(crate) unsafe extern "C" fn destroy_tile_mesh_tile_mesh(this: Ptr) {
    unsafe {
        *this.add(TILE_MESH_M_NAV_MESH).cast::<Navigation>() = Navigation::default();
        ffi::tile_mesh_cleanup(this);
    }
}

// TileMesh::resetCommonSettings
pub(crate) unsafe extern "C" fn tile_mesh_reset_common_settings(this: Ptr) {
    unsafe {
        *this.add(TILE_MESH_M_REGION_MIN_SIZE).cast::<f32>() = 8_f32;
        *this.add(TILE_MESH_M_REGION_MERGE_SIZE).cast::<f32>() = 20_f32;
        *this.add(TILE_MESH_M_MONOTONE_PARTITIONING).cast::<bool>() = false;
        *this.add(TILE_MESH_M_EDGE_MAX_LEN).cast::<f32>() = 12.0f32;
        *this.add(TILE_MESH_M_EDGE_MAX_ERROR).cast::<f32>() = 1.3_f32;
        *this.add(TILE_MESH_M_VERTS_PER_POLY).cast::<f32>() = 6.0f32;
        *this.add(TILE_MESH_M_DETAIL_SAMPLE_DIST).cast::<f32>() = 6.0f32;
        *this.add(TILE_MESH_M_DETAIL_SAMPLE_MAX_ERROR).cast::<f32>() = 1.0f32;
        *this.add(TILE_MESH_M_TILE_SIZE).cast::<f32>() = 128_f32;
        let nmpd_storage = std::pin::pin!(Storage::<28>::new(None));
        let nmpd = nmpd_storage.create(|dst| {
            ffi::init_nav_mesh_parameters(dst);
        });
        ffi::tile_mesh_apply_settings(this, nmpd);
    }
}

// TileMesh::applySettings
pub(crate) unsafe extern "C" fn tile_mesh_apply_settings(this: Ptr, nmp: Ptr) {
    unsafe {
        if !(4u64.wrapping_mul(7i32 as u64) == 28u64) {
            {
                crate::logging::Line::new(FATAL, b"__", b"nav_tiles.cpp", 140)
                    .bytes(b"Failed assert \x22sizeof(float) * 7 == sizeof(NavMeshParameters)\x22")
                    .newline();
            }
        }
        *this.add(TILE_MESH_M_CELL_SIZE).cast::<f32>() =
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_SIZE).cast::<f32>();
        *this.add(TILE_MESH_M_CELL_HEIGHT).cast::<f32>() =
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT).cast::<f32>();
        *this.add(TILE_MESH_M_AGENT_HEIGHT).cast::<f32>() =
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT).cast::<f32>();
        *this.add(TILE_MESH_M_AGENT_RADIUS).cast::<f32>() =
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS).cast::<f32>();
        *this.add(TILE_MESH_M_AGENT_MAX_CLIMB).cast::<f32>() =
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB).cast::<f32>();
        *this.add(TILE_MESH_M_AGENT_MAX_SLOPE).cast::<f32>() =
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE).cast::<f32>();
    }
}

// TileMesh::cleanup
pub(crate) unsafe extern "C" fn tile_mesh_cleanup(this: Ptr) {
    unsafe { build::release(this) }
}

mod build;
pub(crate) mod descriptor;
pub mod tiles;

const _: () = {
    assert!(TILE_MESH_M_NAV_MESH + size_of::<Ptr>() == TILE_MESH_M_NAV_QUERY);
    assert!(TILE_MESH_M_NAV_MESH + size_of::<Navigation>() == TILE_MESH_M_CROWD);
};

pub(crate) use crate::navigation::visit as visit_tiles;

pub(super) unsafe fn serialize(tile: Ptr) -> Option<Vec<u8>> {
    let mesh = unsafe { tile.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>().read() };
    if mesh.is_null() {
        return None;
    }
    let mut out = vec![0; 40];
    let mut count = 0;
    let params = unsafe {
        visit_tiles(mesh, |id, data| {
            out.extend_from_slice(&id.to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(data);
            count += 1;
            Ok(())
        })
    }
    .ok()?;
    out[..40].copy_from_slice(&tiles::header(&params, count));
    Some(out)
}

// The old surface stays live until the complete MSET has been validated
// and installed. Dropping a rejected draft releases every tile it accepted.
fn restore(blob: &[u8]) -> Option<OwnedMesh> {
    let archive = tiles::parse(blob)?;
    let mut mesh = OwnedMesh::restore(archive.params)?;
    for tile in archive.tiles {
        mesh.add(tile.id, tile.data)?;
    }
    Some(mesh)
}

pub(super) unsafe fn install(tile: Ptr, geometry: Ptr, blob: &[u8]) -> bool {
    let Some(surface) = restore(blob) else {
        return false;
    };
    unsafe {
        tile.add(TILE_MESH_M_GEOM).cast::<Ptr>().write(geometry);
        tile_mesh_cleanup(tile);
        (*tile.add(TILE_MESH_M_NAV_MESH).cast::<Navigation>()).install(surface);
    }
    true
}

// TileMesh::handleBuild
pub(crate) unsafe extern "C" fn tile_mesh_handle_build(this: Ptr) -> bool {
    unsafe {
        if (*this.add(TILE_MESH_M_GEOM).cast::<Ptr>()).is_null()
            || (ffi::input_geom_get_mesh(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>())).is_null()
        {
            {
                crate::logging::Line::new(ERROR, b"__", b"nav_tiles.cpp", 249)
                    .bytes(b"buildTiledNavigation: No vertices and triangles.")
                    .newline();
            }
            return false;
        }
        let mut bounds = [[0.0f32; 3]; 2];
        ffi::tile_mesh_get_boundaries((&raw mut bounds).cast(), this);
        let size = *this.add(TILE_MESH_M_TILE_SIZE).cast::<f32>()
            * *this.add(TILE_MESH_M_CELL_SIZE).cast::<f32>();
        let Some(surface) = OwnedMesh::new(
            bounds[0],
            size,
            *this.add(TILE_MESH_M_MAX_TILES).cast::<i32>(),
            *this.add(TILE_MESH_M_MAX_POLYS_PER_TILE).cast::<i32>(),
        ) else {
            crate::logging::Line::new(ERROR, b"__", b"nav_tiles.cpp", 276)
                .bytes(b"buildTiledNavigation: Could not initialize navigation mesh")
                .newline();
            return false;
        };
        (*this.add(TILE_MESH_M_NAV_MESH).cast::<Navigation>()).install(surface);
        if *this.add(TILE_MESH_M_BUILD_ALL).cast::<bool>() {
            ffi::tile_mesh_build_all_tiles(this);
        }
        true
    }
}

// TileMesh::buildAllTiles
pub(crate) unsafe extern "C" fn tile_mesh_build_all_tiles(this: Ptr) {
    unsafe {
        if (*this.add(TILE_MESH_M_GEOM).cast::<Ptr>()).is_null() {
            return;
        }
        if (*this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>()).is_null() {
            return;
        }
        let mesh_bounds_storage = std::pin::pin!(Storage::<24>::new(None));
        let mesh_bounds = mesh_bounds_storage.create(|dst| {
            ffi::tile_mesh_get_boundaries(dst, this);
        });
        let bmin: Ptr = mesh_bounds.add(PAIR_FIRST).add(VEC3_ENTRIES);
        let bmax: Ptr = mesh_bounds.add(PAIR_SECOND).add(VEC3_ENTRIES);
        let grid = tiles::grid(
            &bmin.cast::<[f32; 3]>().read_unaligned(),
            &bmax.cast::<[f32; 3]>().read_unaligned(),
            *this.add(TILE_MESH_M_CELL_SIZE).cast::<f32>(),
            *this.add(TILE_MESH_M_TILE_SIZE).cast::<f32>(),
        );
        let tw: i32 = grid.width;
        let th: i32 = grid.height;
        let tcs: f32 = *this.add(TILE_MESH_M_TILE_SIZE).cast::<f32>()
            * *this.add(TILE_MESH_M_CELL_SIZE).cast::<f32>();
        {
            crate::logging::Line::new(LOG_INFO, b"__", b"nav_tiles.cpp", 371)
                .bytes(b"Navmesh: tile dimensions are ")
                .number((tw) as i32)
                .bytes(b"x")
                .number((th) as i32)
                .newline();
        }
        let mut last_percent: i32 = 0i32;
        let mut last_time: i64 = ffi::time(NULL);
        let start_time: i64 = last_time;
        {
            let mut y: i32 = 0i32;
            while y < th {
                {
                    build::row(
                        this,
                        bmin.cast::<[f32; 3]>().read_unaligned(),
                        bmax.cast::<[f32; 3]>().read_unaligned(),
                        tcs,
                        y,
                        tw,
                    );
                    let percent: f32 = ((y as f32) / (th as f32)) * 100.0f32;
                    let current_time: i64 = ffi::time(NULL);
                    let seconds: i32 = ffi::difftime(current_time, last_time) as i32;
                    if (((percent as i32) != last_percent)
                        && ((percent as i32).wrapping_rem(5i32) == 0i32))
                        || (seconds >= 15i32)
                    {
                        let buffer_storage = std::pin::pin!(Storage::<512>::new(None));
                        let buffer = buffer_storage.zeroed();
                        ffi::sprintf(
                            buffer,
                            c_text(c"Navmesh: %d seconds elapsed, %.2f%% done"),
                            ffi::difftime(current_time, start_time) as i32,
                            percent as f64,
                        );
                        last_percent = percent as i32;
                        last_time = current_time;
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::add_loading_text(tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, buffer);
                            }));
                        }
                    }
                }
                y = y.wrapping_add(1i32);
            }
        }
    }
}

// TileMesh::handleMeshChanged
pub(crate) unsafe extern "C" fn tile_mesh_handle_mesh_changed(this: Ptr, geom: Ptr) {
    unsafe {
        *this.add(TILE_MESH_M_GEOM).cast::<Ptr>() = geom;
        ffi::tile_mesh_cleanup(this);
        (*this.add(TILE_MESH_M_NAV_MESH).cast::<Navigation>()).detach();
    }
}

// TileMesh::SetExplicitBounderies
pub(crate) unsafe extern "C" fn tile_mesh_set_explicit_bounderies(
    this: Ptr,
    mut min: crate::view::Components<3>,
    mut max: crate::view::Components<3>,
) {
    let min = (&raw mut min).cast::<u8>();
    let max = (&raw mut max).cast::<u8>();
    unsafe {
        *this.add(TILE_MESH_M_USE_EXPLICIT_BOUNDERIES).cast::<bool>() = true;
        view::Components::<3>::load(min).store(this.add(TILE_MESH_M_BMIN));
        view::Components::<3>::load(max).store(this.add(TILE_MESH_M_BMAX));
    }
}

// TileMesh::GetBoundaries
pub(crate) unsafe extern "C" fn tile_mesh_get_boundaries(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if *this.add(TILE_MESH_M_USE_EXPLICIT_BOUNDERIES).cast::<bool>() {
            ffi::init_pair(
                output,
                this.add(TILE_MESH_M_BMIN),
                this.add(TILE_MESH_M_BMAX),
            );
            output
        } else {
            let bmin: Ptr =
                ffi::input_geom_get_mesh_bounds_min(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>());
            let bmax: Ptr =
                ffi::input_geom_get_mesh_bounds_max(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>());
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::init_pair_2(
                    output,
                    tmp.create(|dst| {
                        (view::Components::<3>([
                            *bmin.cast::<f32>(),
                            *bmin.wrapping_add(4).cast::<f32>(),
                            *bmin.wrapping_add(8).cast::<f32>(),
                        ]))
                        .store(dst);
                    }),
                    tmp_2.create(|dst| {
                        (view::Components::<3>([
                            *bmax.cast::<f32>(),
                            *bmax.wrapping_add(4).cast::<f32>(),
                            *bmax.wrapping_add(8).cast::<f32>(),
                        ]))
                        .store(dst);
                    }),
                );
                output
            }
        }
    }
}

// TileMesh::getNavMesh
pub(crate) unsafe extern "C" fn tile_mesh_get_nav_mesh(this: Ptr) -> Ptr {
    unsafe { *this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>() }
}

// TileMesh::handleSettings
pub(crate) unsafe extern "C" fn tile_mesh_handle_settings(this: Ptr) {
    unsafe {
        ffi::tile_mesh_handle_common_settings(this);
        if !(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>()).is_null() {
            let bmin: Ptr =
                ffi::input_geom_get_mesh_bounds_min(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>());
            let bmax: Ptr =
                ffi::input_geom_get_mesh_bounds_max(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>());
            let grid = tiles::grid(
                &bmin.cast::<[f32; 3]>().read_unaligned(),
                &bmax.cast::<[f32; 3]>().read_unaligned(),
                *this.add(TILE_MESH_M_CELL_SIZE).cast::<f32>(),
                *this.add(TILE_MESH_M_TILE_SIZE).cast::<f32>(),
            );
            *this.add(TILE_MESH_M_MAX_TILES).cast::<i32>() = grid.max_tiles;
            *this.add(TILE_MESH_M_MAX_POLYS_PER_TILE).cast::<i32>() = grid.max_polys;
        } else {
            *this.add(TILE_MESH_M_MAX_TILES).cast::<i32>() = 0i32;
            *this.add(TILE_MESH_M_MAX_POLYS_PER_TILE).cast::<i32>() = 0i32;
        }
        let msg_storage = std::pin::pin!(Storage::<64>::new(None));
        let msg = msg_storage.zeroed();
        ffi::snprintf(
            msg,
            64i32 as u64,
            c_text(c"Build Time: %.1fms"),
            *this.add(TILE_MESH_M_TOTAL_BUILD_TIME_MS).cast::<f32>() as f64,
        );
    }
}

// TileMesh::handleCommonSettings
pub(crate) unsafe extern "C" fn tile_mesh_handle_common_settings(this: Ptr) {
    unsafe {
        if !(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>()).is_null() {
            let bmin: Ptr =
                ffi::input_geom_get_mesh_bounds_min(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>());
            let bmax: Ptr =
                ffi::input_geom_get_mesh_bounds_max(*this.add(TILE_MESH_M_GEOM).cast::<Ptr>());
            let mut gw: i32 = 0i32;
            let mut gh: i32 = 0i32;
            super::bake_io::grid_size(
                bmin,
                bmax,
                *this.add(TILE_MESH_M_CELL_SIZE).cast::<f32>(),
                (&raw mut gw).cast::<u8>(),
                (&raw mut gh).cast::<u8>(),
            );
            let text_storage = std::pin::pin!(Storage::<64>::new(None));
            let text = text_storage.zeroed();
            ffi::snprintf_2(text, 64i32 as u64, c_text(c"Voxels  %d x %d"), gw, gh);
        }
    }
}

crate::class::root_class!("8TileMesh";
    destroy_tile_mesh_tile_mesh,
    delete);

unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        destroy_tile_mesh_tile_mesh(p);
        crate::view::allocations::delete_scalar::<344>(p);
    }
}
