//! Overdone TileMesh::buildTileMesh, translated to Rust. Only the
//! source geometry and finished tile are borrowed across the ABI.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::ai::bake;
use descriptor::Source;
use std::{mem::offset_of, ptr, slice};
type Point = [f32; 3];

#[repr(C)]
struct Chunk {
    low: [f32; 2],
    high: [f32; 2],
    first: i32,
    count: i32,
}
#[repr(C)]
struct Chunks {
    nodes: *const Chunk,
    count: i32,
    faces: *const [i32; 3],
    triangles: i32,
    largest: i32,
}
#[repr(C)]
struct Volume {
    points: [Point; 12],
    low: f32,
    high: f32,
    count: i32,
    area: i32,
}
#[repr(C)]
struct Config {
    width: i32,
    depth: i32,
    side: i32,
    border: i32,
    size: f32,
    rise: f32,
    low: Point,
    high: Point,
    slope: f32,
    height: i32,
    climb: i32,
    radius: i32,
    max_edge: i32,
    error: f32,
    min: i32,
    merge: i32,
    nvp: i32,
    step: f32,
    accuracy: f32,
}
#[repr(C)]
struct PolyView {
    vertices: *const [u16; 3],
    polygons: *const u16,
    regions: *const u16,
    flags: *const u16,
    areas: *const u8,
    vertex_count: i32,
    polygon_count: i32,
    capacity: i32,
    nvp: i32,
    low: Point,
    high: Point,
    size: f32,
    rise: f32,
    border: i32,
    error: f32,
}
/// The editor can query the last polygon mesh through getPolyMesh().
/// Keep that view alive until cleanup, with a single owner for its buffers.
#[repr(C)]
struct LastBake {
    view: PolyView,
    mesh: bake::Mesh,
    flags: Vec<u16>,
}
const _: () = {
    assert!(size_of::<Config>() == 92 && offset_of!(Config, step) == 84);
    assert!(size_of::<Chunk>() == 24 && offset_of!(Chunks, faces) == 16);
    assert!(size_of::<Volume>() == 160 && offset_of!(Volume, area) == 156);
    assert!(size_of::<PolyView>() == 96 && offset_of!(PolyView, low) == 56);
    assert!(offset_of!(LastBake, view) == 0);
};

pub(super) unsafe fn release(this: Ptr) {
    unsafe {
        let old = ptr::replace(this.add(TILE_MESH_M_PMESH).cast::<Ptr>(), NULL);
        if !old.is_null() {
            drop(Box::from_raw(old.cast::<LastBake>()));
        }
    }
}
impl Config {
    unsafe fn new(this: Ptr, mut low: Point, mut high: Point) -> Option<Self> {
        let get = |offset: usize| unsafe { *this.add(offset).cast::<f32>() };
        let size = get(TILE_MESH_M_CELL_SIZE);
        let rise = get(TILE_MESH_M_CELL_HEIGHT);
        if size <= 0. || rise <= 0. || !rise.is_finite() || !size.is_finite() {
            return None;
        }
        let radius = (get(TILE_MESH_M_AGENT_RADIUS) / size).ceil() as i32;
        let side = get(TILE_MESH_M_TILE_SIZE) as i32;
        let border = radius.checked_add(3)?;
        let width = side.checked_add(border.checked_mul(2)?)?;
        if radius < 0 || side <= 0 || width > 8192 {
            return None;
        }
        for i in [0, 2] {
            low[i] -= border as f32 * size;
            high[i] += border as f32 * size;
        }
        let samples = get(TILE_MESH_M_DETAIL_SAMPLE_DIST);
        let square = |v: f32| (v * v) as i32;
        Some(Self {
            width,
            depth: width,
            side,
            border,
            size,
            rise,
            low,
            high,
            slope: get(TILE_MESH_M_AGENT_MAX_SLOPE),
            height: (get(TILE_MESH_M_AGENT_HEIGHT) / rise).ceil() as i32,
            climb: (get(TILE_MESH_M_AGENT_MAX_CLIMB) / rise).floor() as i32,
            radius,
            max_edge: (get(TILE_MESH_M_EDGE_MAX_LEN) / size) as i32,
            error: get(TILE_MESH_M_EDGE_MAX_ERROR),
            min: square(get(TILE_MESH_M_REGION_MIN_SIZE)),
            merge: square(get(TILE_MESH_M_REGION_MERGE_SIZE)),
            nvp: get(TILE_MESH_M_VERTS_PER_POLY) as i32,
            step: if samples < 0.9 { 0. } else { size * samples },
            accuracy: rise * get(TILE_MESH_M_DETAIL_SAMPLE_MAX_ERROR),
        })
    }

    // SAFETY: the tile owner lends both the vertex buffer and the triangle
    // tree for this batch. Raw handles stay on the owner thread.
    unsafe fn prepare<'a>(self, geom: Ptr, monotone: bool) -> Option<Request<'a>> {
        let source = unsafe { ffi::input_geom_get_mesh(geom) };
        let ptr = unsafe { ffi::input_geom_get_chunky_mesh(geom) };
        if source.is_null() || ptr.is_null() {
            return None;
        }
        let chunks = unsafe { &*ptr.cast::<Chunks>() };
        let count = unsafe { ffi::rc_mesh_loader_obj_get_vert_count(source) };
        let vertices = unsafe { ffi::rc_mesh_loader_obj_get_verts(source) };
        if count <= 0 || vertices.is_null() || chunks.nodes.is_null() || chunks.faces.is_null() {
            return None;
        }
        let mut ids = [0i32; 4096];
        let corners = |p: Point| [p[0], p[2]];
        let n = unsafe {
            ffi::rc_get_chunks_overlapping_rect(
                ptr,
                corners(self.low).as_mut_ptr().cast(),
                corners(self.high).as_mut_ptr().cast(),
                ids.as_mut_ptr().cast(),
                ids.len() as i32,
            )
        };
        if n <= 0 {
            return None;
        }
        let vertices = unsafe { slice::from_raw_parts(vertices.cast::<Point>(), count as usize) };
        let nodes =
            unsafe { slice::from_raw_parts(chunks.nodes, usize::try_from(chunks.count).ok()?) };
        let faces =
            unsafe { slice::from_raw_parts(chunks.faces, usize::try_from(chunks.triangles).ok()?) };
        let mut ranges = Vec::with_capacity(n as usize);
        let mut triangles = 0i32;
        for &idx in ids.get(..n as usize)? {
            let chunk = nodes.get(idx as usize)?;
            let range = chunk.first as usize..chunk.first.checked_add(chunk.count)? as usize;
            triangles = triangles.checked_add(chunk.count)?;
            ranges.push(faces.get(range)?);
        }
        let n = unsafe { ffi::input_geom_get_convex_volume_count(geom) };
        let volumes = if n > 0 {
            unsafe {
                slice::from_raw_parts(
                    ffi::input_geom_get_convex_volumes(geom).cast::<Volume>(),
                    n as usize,
                )
            }
        } else {
            &[]
        };
        Some(Request {
            cfg: self,
            monotone,
            volumes,
            vertices,
            ranges,
            triangles,
        })
    }
    fn surface(&self, request: &Request<'_>) -> Option<bake::Solid> {
        let vertices = request.vertices;
        let mut solid = bake::Solid::new(bake::Grid {
            width: self.width as usize,
            depth: self.depth as usize,
            low: self.low,
            high: self.high,
            size: self.size,
            rise: self.rise,
        })?;
        let threshold = libm::cosf(self.slope / 180. * std::f32::consts::PI);
        for &range in &request.ranges {
            for &[a, b, c] in range {
                let points = [
                    *vertices.get(a as usize)?,
                    *vertices.get(b as usize)?,
                    *vertices.get(c as usize)?,
                ];
                let area = if bake::walkable(points, threshold) {
                    bake::WALKABLE
                } else {
                    0
                };
                solid.rasterize(points, area, self.climb);
            }
        }
        Some(solid)
    }
    fn generate(
        &self,
        mut solid: bake::Solid,
        volumes: &[Volume],
        monotone: bool,
    ) -> Option<(bake::Mesh, bake::Detail)> {
        solid.obstacles(self.climb);
        solid.ledges(self.height, self.climb);
        solid.headroom(self.height);
        let mut field = solid.compact(self.height, self.climb);
        drop(solid);
        field.erode(self.radius);
        for volume in volumes {
            let poly = volume.points.get(..volume.count as usize)?;
            field.mark(poly, volume.low, volume.high, volume.area as u8);
        }
        let (border, min, merge) = (self.border as usize, self.min as usize, self.merge as usize);
        let ok = if monotone {
            field.monotone(border, min, merge)
        } else {
            field.distance_field();
            field.watershed(border, min, merge)
        };
        if !ok {
            return None;
        }
        let outlines = field.contours(self.error, self.max_edge);
        if outlines.contours.is_empty() {
            return None;
        }
        let mesh = outlines.mesh(self.nvp as usize)?;
        let detail = mesh.detail(&field, self.step, self.accuracy)?;
        Some((mesh, detail))
    }
}

impl LastBake {
    fn own(mut mesh: bake::Mesh) -> Box<Self> {
        let flags = mesh
            .areas
            .iter_mut()
            .map(|area| {
                if *area == bake::WALKABLE {
                    *area = SAMPLE_POLYAREA_GROUND as u8;
                }
                (match *area as u32 {
                    SAMPLE_POLYAREA_GROUND | SAMPLE_POLYAREA_GRASS | SAMPLE_POLYAREA_ROAD => {
                        SAMPLE_POLYFLAGS_WALK
                    }
                    SAMPLE_POLYAREA_WATER => SAMPLE_POLYFLAGS_SWIM,
                    SAMPLE_POLYAREA_DOOR => SAMPLE_POLYFLAGS_WALK | SAMPLE_POLYFLAGS_DOOR,
                    _ => 0,
                }) as u16
            })
            .collect::<Vec<_>>();
        let view = PolyView {
            vertices: mesh.vertices.as_ptr(),
            polygons: mesh.polygons.as_ptr(),
            regions: mesh.regions.as_ptr(),
            flags: flags.as_ptr(),
            areas: mesh.areas.as_ptr(),
            vertex_count: mesh.vertices.len() as i32,
            polygon_count: mesh.areas.len() as i32,
            capacity: mesh.areas.len() as i32,
            nvp: mesh.nvp as i32,
            low: mesh.grid.low,
            high: mesh.grid.high,
            size: mesh.grid.size,
            rise: mesh.grid.rise,
            border: mesh.border,
            error: mesh.max_error,
        };
        Box::new(Self { view, mesh, flags })
    }
}

struct Request<'a> {
    cfg: Config,
    monotone: bool,
    volumes: &'a [Volume],
    vertices: &'a [Point],
    ranges: Vec<&'a [[i32; 3]]>,
    triangles: i32,
}
type ResultTile = (bake::Mesh, bake::Detail);
impl Request<'_> {
    fn bake(&self) -> Option<ResultTile> {
        self.cfg
            .generate(self.cfg.surface(self)?, self.volumes, self.monotone)
    }
}

unsafe fn input<'a>(this: Ptr, lo: Point, hi: Point) -> Option<Request<'a>> {
    unsafe {
        let geom = *this.add(TILE_MESH_M_GEOM).cast::<Ptr>();
        if geom.is_null() {
            return None;
        }
        let monotone = *this.add(TILE_MESH_M_MONOTONE_PARTITIONING).cast::<bool>();
        Config::new(this, lo, hi)?.prepare(geom, monotone)
    }
}

unsafe fn publish(
    this: Ptr,
    x: i32,
    z: i32,
    request: Request<'_>,
    baked: Option<ResultTile>,
) -> Option<(Ptr, i32)> {
    unsafe {
        *this.add(TILE_MESH_M_TILE_TRI_COUNT).cast::<i32>() = request.triangles;
        let (mesh, detail) = baked?;
        let cfg = request.cfg;
        let geom = *this.add(TILE_MESH_M_GEOM).cast::<Ptr>();
        this.add(TILE_MESH_M_CFG).cast::<Config>().write(cfg);
        let owned = LastBake::own(mesh);
        let p = &owned.view;
        let mut source = Source {
            vertices: p.vertices,
            vertex_count: p.vertex_count,
            cells: p.polygons,
            flags: p.flags,
            areas: p.areas,
            polygons: p.polygon_count,
            sides: p.nvp,
            detail: detail.parts.as_ptr(),
            points: detail.vertices.as_ptr(),
            point_count: detail.vertices.len() as i32,
            triangles: detail.triangles.as_ptr(),
            triangle_count: detail.triangles.len() as i32,
            jumps: ffi::input_geom_get_off_mesh_connection_verts(geom).cast(),
            radii: ffi::input_geom_get_off_mesh_connection_rads(geom).cast(),
            jump_flags: ffi::input_geom_get_off_mesh_connection_flags(geom).cast(),
            jump_areas: ffi::input_geom_get_off_mesh_connection_areas(geom).cast(),
            directions: ffi::input_geom_get_off_mesh_connection_dirs(geom).cast(),
            identities: ffi::input_geom_get_off_mesh_connection_id(geom).cast(),
            jump_count: ffi::input_geom_get_off_mesh_connection_count(geom),
            user: 0,
            x,
            z,
            layer: 0,
            low: p.low,
            high: p.high,
            height: *this.add(TILE_MESH_M_AGENT_HEIGHT).cast::<f32>(),
            radius: *this.add(TILE_MESH_M_AGENT_RADIUS).cast::<f32>(),
            climb: *this.add(TILE_MESH_M_AGENT_MAX_CLIMB).cast::<f32>(),
            width: p.size,
            rise: p.rise,
            tree: true,
        };
        let (mut bytes, mut len) = (NULL, 0i32);
        let success = ffi::dt_create_nav_mesh_data(
            (&raw mut source).cast(),
            (&raw mut bytes).cast(),
            (&raw mut len).cast(),
        );
        *this.add(TILE_MESH_M_PMESH).cast::<Ptr>() = Box::into_raw(owned).cast();
        success.then_some((bytes, len))
    }
}

/// Only the pure, CPU-intensive stage runs in parallel. The caller owns
/// the editor state, custom allocator, tile salts and portal connections.
/// Cap the number of finished meshes waiting for ordered publication.
pub(super) unsafe fn row(this: Ptr, lo: Point, hi: Point, size: f32, y: i32, width: i32) {
    const WINDOW: i32 = 32;
    unsafe {
        for start in (0..width).step_by(WINDOW as usize) {
            let end = width.min(start.saturating_add(WINDOW));
            let requests = (start..end)
                .map(|x| {
                    let [a, b] = tiles::bounds(&lo, &hi, size, x, y);
                    input(this, a, b)
                })
                .collect::<Vec<_>>();
            let meshes = crate::job::ordered(&requests, |job| job.as_ref()?.bake());
            for (x, (request, baked)) in (start..end).zip(requests.into_iter().zip(meshes)) {
                let [a, b] = tiles::bounds(&lo, &hi, size, x, y);
                this.add(TILE_MESH_M_TILE_BMIN).cast::<Point>().write(a);
                this.add(TILE_MESH_M_TILE_BMAX).cast::<Point>().write(b);
                release(this);
                *this.add(TILE_MESH_M_TILE_MEM_USAGE).cast::<f32>() = 0.;
                *this.add(TILE_MESH_M_TILE_BUILD_TIME).cast::<f32>() = 0.;
                let Some(input) = request else { continue };
                let Some((data, len)) = publish(this, x, y, input, baked) else {
                    continue;
                };
                *this.add(TILE_MESH_M_TILE_MEM_USAGE).cast::<f32>() = len as f32 / 1024.;
                let nav = *this.add(TILE_MESH_M_NAV_MESH).cast::<Ptr>();
                let previous = ffi::dt_nav_mesh_get_tile_ref_at(nav, x, y, 0);
                ffi::dt_nav_mesh_remove_tile(nav, previous, NULL, NULL);
                let status =
                    ffi::dt_nav_mesh_add_tile(nav, data, len, DT_TILE_FREE_DATA as i32, 0, NULL);
                if crate::ai::failed(status) {
                    ffi::dt_free(data);
                }
            }
        }
    }
}
