//! AI/tilemesh from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/tilemesh.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view, zero_bytes};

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
const DT_MESH_TILE_HEADER: usize = 8;
const DT_MESH_TILE_DATA_SIZE: usize = 88;
const DT_MESH_TILE_DATA: usize = 80;
const TILE_MESH_M_GEOM: usize = 168;
const PAIR_FIRST: usize = 0;
const VEC3_ENTRIES: usize = 0;
const DT_NAV_MESH_PARAMS_ORIG: usize = 0;
const DT_NAV_MESH_PARAMS_TILE_WIDTH: usize = 12;
const DT_NAV_MESH_PARAMS_TILE_HEIGHT: usize = 16;
const DT_NAV_MESH_PARAMS_MAX_TILES: usize = 20;
const DT_NAV_MESH_PARAMS_MAX_POLYS: usize = 24;
const PAIR_SECOND: usize = 12;
const TILE_MESH_M_CFG: usize = 64;
const TILE_MESH_M_BMIN: usize = 316;
const TILE_MESH_M_BMAX: usize = 328;
const FATAL: u32 = 32u32;
const ERROR: u32 = 16u32;
const DT_ALLOC_PERM: u32 = 0u32;
const DT_TILE_FREE_DATA: u32 = 1u32;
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
        *this.add(TILE_MESH_M_NAV_QUERY).cast::<Ptr>() = ffi::dt_alloc_nav_mesh_query();
        *this.add(TILE_MESH_M_CROWD).cast::<Ptr>() = NULL; // No crowd agent is attached. Gameplay drives its own characters.
        *this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>() = ffi::dt_alloc_nav_mesh();
        ffi::memset(this.add(TILE_MESH_M_TILE_BMIN), 0i32, 12u64);
        ffi::memset(this.add(TILE_MESH_M_TILE_BMAX), 0i32, 12u64);
    }
}

// TileMesh::~TileMesh
pub(crate) unsafe extern "C" fn destroy_tile_mesh_tile_mesh(this: Ptr) {
    unsafe {
        ffi::dt_free_nav_mesh_query(*this.add(TILE_MESH_M_NAV_QUERY).cast::<Ptr>());
        ffi::dt_free_nav_mesh(*this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>());
        ffi::tile_mesh_cleanup(this);
        *this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>() = NULL;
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
mod descriptor;
pub mod tiles;

/// The descriptor borrows Detour's immutable storage. Neither the tile
/// visitor nor the writer may mutate the mesh while these slices exist.
struct MeshView(Ptr);

impl MeshView {
    unsafe fn archive(&self) -> Result<tiles::Archive<'_>, &'static str> {
        let mesh = self.0;
        if mesh.is_null() {
            return Err("missing mesh on a loaded navigation surface");
        }
        // dtCreateNavMeshData initializes the full DNAV allocation.
        unsafe {
            let params = ffi::dt_nav_mesh_get_params(mesh).cast::<tiles::Parameters>();
            let count = ffi::dt_nav_mesh_get_max_tiles(mesh);
            if params.is_null() || !(0..=1 << 22).contains(&count) {
                return Err("invalid navigation grid");
            }
            let mut tiles = Vec::new();
            for i in 0..count {
                let tile = ffi::dt_nav_mesh_get_tile(mesh, i);
                if tile.is_null() || tile.add(DT_MESH_TILE_HEADER).cast::<Ptr>().read().is_null() {
                    continue;
                }
                let size = tile.add(DT_MESH_TILE_DATA_SIZE).cast::<i32>().read();
                let data = tile.add(DT_MESH_TILE_DATA).cast::<Ptr>().read();
                if data.is_null() || size == 0 {
                    continue;
                }
                let id = ffi::dt_nav_mesh_get_tile_ref(mesh, tile);
                if size < tiles::HEADER as i32 || id == 0 {
                    return Err("invalid loaded navigation tile");
                }
                tiles.push(tiles::Tile {
                    id,
                    data: std::slice::from_raw_parts(data, size as usize),
                });
            }
            Ok(tiles::Archive {
                params: &*params,
                tiles,
            })
        }
    }
}

pub(crate) unsafe fn visit_tiles(
    mesh: Ptr,
    mut visit: impl FnMut(u32, &[u8]) -> Result<(), &'static str>,
) -> Result<[u8; 28], &'static str> {
    let view = MeshView(mesh);
    let archive = unsafe { view.archive()? };
    for tile in archive.tiles {
        visit(tile.id, tile.data)?;
    }
    Ok(*archive.params)
}

// TileMesh::loadAllMem
pub(crate) unsafe extern "C" fn tile_mesh_load_all_mem(_this: Ptr, bytes: Ptr, length: u64) -> Ptr {
    unsafe {
        if bytes.is_null() || length > isize::MAX as u64 {
            return NULL;
        }
        let source = std::slice::from_raw_parts(bytes, length as usize);
        let Some(archive) = tiles::parse(source) else {
            return NULL;
        };
        // Parameters contain 32-bit values. MSET itself need not be aligned.
        let mut params = archive.params.as_ptr().cast::<[u32; 7]>().read_unaligned();
        let mesh = ffi::dt_alloc_nav_mesh();
        if mesh.is_null() {
            return NULL;
        }
        if crate::ai::failed(ffi::dt_nav_mesh_init(mesh, (&raw mut params).cast())) {
            ffi::dt_free_nav_mesh(mesh);
            return NULL;
        }
        for tile in archive.tiles {
            let n = tile.data.len();
            let data = ffi::dt_alloc(n as u64, DT_ALLOC_PERM);
            if data.is_null() {
                ffi::dt_free_nav_mesh(mesh);
                return NULL;
            }
            std::ptr::copy_nonoverlapping(tile.data.as_ptr(), data, n);
            if crate::ai::failed(ffi::dt_nav_mesh_add_tile(
                mesh,
                data,
                n as i32,
                DT_TILE_FREE_DATA as i32,
                tile.id,
                NULL,
            )) {
                // Detour takes ownership only on success.
                ffi::dt_free(data);
                ffi::dt_free_nav_mesh(mesh);
                return NULL;
            }
        }
        mesh
    }
}

pub(super) unsafe fn serialize(tile: Ptr) -> Option<Vec<u8>> {
    let mesh = unsafe { tile.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>().read() };
    if mesh.is_null() {
        return None;
    }
    let view = MeshView(mesh);
    let archive = unsafe { view.archive() }.ok()?;
    let mut out = Vec::new();
    archive
        .write(|part| {
            out.extend_from_slice(part);
            true
        })
        .then_some(out)
}

pub(super) unsafe fn install(tile: Ptr, blob: &[u8]) -> bool {
    unsafe {
        let mesh = tile_mesh_load_all_mem(tile, blob.as_ptr().cast_mut(), blob.len() as u64);
        if mesh.is_null() {
            return false;
        }
        let query = ffi::dt_alloc_nav_mesh_query();
        if query.is_null() || crate::ai::failed(ffi::dt_nav_mesh_query_init(query, mesh, 2048)) {
            ffi::dt_free_nav_mesh_query(query);
            ffi::dt_free_nav_mesh(mesh);
            return false;
        }
        ffi::dt_free_nav_mesh_query(tile.add(TILE_MESH_M_NAV_QUERY).cast::<Ptr>().replace(query));
        ffi::dt_free_nav_mesh(tile.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>().replace(mesh));
        true
    }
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
        ffi::dt_free_nav_mesh(*this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>());
        *this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>() = ffi::dt_alloc_nav_mesh();
        if (*this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>()).is_null() {
            {
                crate::logging::Line::new(ERROR, b"__", b"nav_tiles.cpp", 257)
                    .bytes(b"buildTiledNavigation: Could not allocate navmesh.")
                    .newline();
            }
            return false;
        }
        let params_storage = std::pin::pin!(Storage::<28>::new(None));
        let params = params_storage.create(|dst| {
            zero_bytes(dst, 28);
        });
        let mesh_bounds_storage = std::pin::pin!(Storage::<24>::new(None));
        let mesh_bounds = mesh_bounds_storage.create(|dst| {
            ffi::tile_mesh_get_boundaries(dst, this);
        });
        let bmin: Ptr = mesh_bounds.add(PAIR_FIRST).add(VEC3_ENTRIES);
        ffi::rc_vcopy(params.add(DT_NAV_MESH_PARAMS_ORIG), bmin);
        *params.add(DT_NAV_MESH_PARAMS_TILE_WIDTH).cast::<f32>() =
            *this.add(TILE_MESH_M_TILE_SIZE).cast::<f32>()
                * *this.add(TILE_MESH_M_CELL_SIZE).cast::<f32>();
        *params.add(DT_NAV_MESH_PARAMS_TILE_HEIGHT).cast::<f32>() =
            *this.add(TILE_MESH_M_TILE_SIZE).cast::<f32>()
                * *this.add(TILE_MESH_M_CELL_SIZE).cast::<f32>();
        *params.add(DT_NAV_MESH_PARAMS_MAX_TILES).cast::<i32>() =
            *this.add(TILE_MESH_M_MAX_TILES).cast::<i32>();
        *params.add(DT_NAV_MESH_PARAMS_MAX_POLYS).cast::<i32>() =
            *this.add(TILE_MESH_M_MAX_POLYS_PER_TILE).cast::<i32>();
        let mut status: u32 = 0u32;
        status = ffi::dt_nav_mesh_init(*this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>(), params);
        if crate::ai::failed(status) {
            {
                crate::logging::Line::new(ERROR, b"__", b"nav_tiles.cpp", 276)
                    .bytes(b"buildTiledNavigation: Could not init navmesh.")
                    .newline();
            }
            return false;
        }
        status = ffi::dt_nav_mesh_query_init(
            *this.add(TILE_MESH_M_NAV_QUERY).cast::<Ptr>(),
            *this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>(),
            2048i32,
        );
        if crate::ai::failed(status) {
            {
                crate::logging::Line::new(ERROR, b"__", b"nav_tiles.cpp", 282)
                    .bytes(b"buildTiledNavigation: Could not init Detour navmesh query")
                    .newline();
            }
            return false;
        }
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
        ffi::dt_free_nav_mesh(*this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>());
        *this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>() = NULL;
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
