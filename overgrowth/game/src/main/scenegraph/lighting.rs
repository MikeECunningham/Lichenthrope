//! Per-view clustered lighting. The scene is read after PreDrawCamera (which
//! can add decals). Only numerical scratch data survives the render pass.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::graphics::transform::{self, M, V};
mod bounds;
mod table;
use bounds::{Bounds, Grid, Status};
use table::Table;

/// Owned by the Bevy view entity. No scene, script or graphics handles.
#[derive(Default)]
pub struct ViewLighting {
    pub(crate) rays: crate::graphics::raytrace::View,
    table: Table,
    clipping: bool,
    data: Vec<f32>,
}

struct Camera<'a> {
    pub view: &'a M,
    pub projection: &'a M,
    pub lo: &'a V,
    pub hi: &'a V,
    pub near: f32,
    pub mult: f32,
    pub dims: [u32; 3],
}
#[repr(C)]
pub(crate) struct Light {
    pub id: u32,
    pub position: V,
    pub color: V,
    pub radius: f32,
}
const _: () = assert!(size_of::<Light>() == 32);
impl Camera<'_> {
    fn cells(&self, status: Status, mut b: Bounds) -> Result<Option<Grid>, Status> {
        let mut grid = [0; 6];
        let [w, h, d] = self.dims;
        let status = if status == Status::Visible {
            bounds::grid(
                &mut b, self.lo, self.hi, w, h, d, self.near, self.mult, &mut grid,
            )
        } else {
            status
        };
        match status {
            Status::Culled | Status::Degenerate => Ok(None),
            Status::Visible => Ok(Some(grid)),
            _ => Err(status),
        }
    }

    fn light(&self, light: &Light) -> Result<Option<Grid>, Status> {
        let mut point = [0.; 4];
        let [x, y, z] = light.position;
        transform::point(&mut point, self.view, &[x, y, z, 1.]);
        let r = light.radius * 0.5;
        let min = std::array::from_fn(|i| point[i] - r);
        if min[2] > -self.near {
            return Ok(None);
        }
        let max = std::array::from_fn(|i| point[i] + r);
        let mut b = Bounds::default();
        let status = bounds::view(&min, &max, self.projection, self.near, &mut b);
        self.cells(status, b)
    }
}

impl ViewLighting {
    /// SAFETY: the game thread owns a live, stable scene and there are no
    /// mutations to the scene's decal and light collections during this call.
    unsafe fn collect(&mut self, scene: Ptr, camera: &Camera) -> Option<usize> {
        self.table.pending.clear();
        self.data.clear();
        unsafe {
            if crate::globals::NO_DECAL_ELEMENTS.get() {
                self.table.encode(camera.dims, 0)?;
                return Some(0);
            }
            {
                let normals = crate::internal::config::lookup::boolean("decal_normals");
                let objects =
                    view::elements::<8>(scene.add(SCENE_GRAPH_DECAL_OBJECTS)).read_slice::<Ptr>();
                for &decal in objects {
                    if decal.is_null() || !*decal.add(OBJECT_ENABLED).cast::<bool>() {
                        continue;
                    }
                    let mut b = Bounds::default();
                    let status = bounds::project(
                        &*decal.add(OBJECT_BOX).cast::<bounds::Volume>(),
                        &*ffi::object_get_transform(decal).cast::<M>(),
                        camera.view,
                        camera.projection,
                        camera.near,
                        &mut b,
                    );
                    match camera.cells(status, b) {
                        Ok(Some(grid)) => self.decal(decal, grid, normals),
                        Ok(None) => {}
                        Err(error) => anonymous_namespace_log_invalid_cluster_bounds(
                            error as i32,
                            decal,
                            c_text(c"decal"),
                        ),
                    }
                }
            }
            let split = self.table.pending.len();
            let lights = view::elements::<32>(scene.add(
                SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION + DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS,
            ))
            .read_slice::<Light>();
            for light in lights {
                match camera.light(light) {
                    Ok(Some(grid)) => {
                        self.table.pending.push(grid);
                        self.data.extend(light.position);
                        self.data.push(light.radius * 0.5);
                        self.data.extend(light.color);
                        self.data.push(0.);
                    }
                    Ok(None) => {}
                    Err(error) => anonymous_namespace_log_invalid_cluster_bounds(
                        error as i32,
                        NULL,
                        c_text(c"light"),
                    ),
                }
            }
            self.table.encode(camera.dims, split)?;
            Some(split)
        }
    }

    unsafe fn decal(&mut self, dec: Ptr, grid: Grid, normals: bool) {
        unsafe {
            let texture = ffi::reference_counter_get(dec.add(DECAL_OBJECT_TEXTURE));
            let file = ffi::asset_ref_get_3(dec.add(DECAL_OBJECT_DECAL_FILE_REF));
            if texture.is_null() || file.is_null() {
                return;
            }
            let uv = |id: usize| {
                texture
                    .add(id + TEXTURE_ATLAS_REF_UV_START)
                    .cast::<[f32; 4]>()
                    .read_unaligned()
            };
            let tint = dec.add(DECAL_OBJECT_COLOR_TINT_COMPONENT);
            let gain = 1. + *tint.add(COLOR_TINT_COMPONENT_OVERBRIGHT).cast::<f32>() * 0.3;
            self.table.pending.push(grid);
            self.data
                .extend(ffi::object_get_scale(dec).cast::<V>().read());
            self.data
                .push(*dec.add(DECAL_OBJECT_SPAWN_TIME).cast::<f32>());
            self.data.extend(
                ffi::object_get_rotation(dec)
                    .add(QUATERNION_ENTRIES)
                    .cast::<[f32; 4]>()
                    .read(),
            );
            self.data
                .extend(ffi::object_get_translation(dec).cast::<V>().read());
            self.data.push(0.);
            self.data.extend(
                tint.add(COLOR_TINT_COMPONENT_TINT)
                    .cast::<V>()
                    .read()
                    .map(|x| x * gain),
            );
            self.data
                .push(*file.add(DECAL_FILE_SPECIAL_TYPE).cast::<i32>() as f32 + 0.5);
            self.data.extend(uv(DECAL_TEXTURE_COLOR_TEXTURE_REF));
            self.data.extend(if normals {
                uv(DECAL_TEXTURE_NORMAL_TEXTURE_REF)
            } else {
                [0.; 4]
            });
        }
    }
}

/// std140 shader contract. Keep counts, light offset units and padding explicit.
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct ClusterInfo {
    dims: [u32; 3],
    decals: u32,
    lights: u32,
    light_indices: u32, // uints from start of cluster texture
    light_data: u32,    // vec4s from start of data texture
    width: u32,
    inverse: M,
    viewport: [f32; 4],
    near: f32,
    mult: f32,
    _pad: [f32; 2],
}
const _: () = assert!(size_of::<ClusterInfo>() == 128);

// Every view publishes after culling its own lights. Keep only plain
// numbers in this render-thread cache. No address is ever dereferenced
// through it. A fresh view, scene teardown or device reset invalidates it.
struct Prepared {
    scene: usize,
    data: ClusterInfo,
    range: Option<(u64, u32, u32)>,
}
impl Prepared {
    fn active(&self, scene: usize, frame: u64) -> Option<(u32, u32)> {
        let (published, buffer, offset) = self.range?;
        (self.scene == scene && frame == published).then_some((buffer, offset))
    }
}
thread_local! {
    static PREPARED: std::cell::RefCell<Option<Prepared>> = const { std::cell::RefCell::new(None) };
}
pub(crate) fn clear() {
    PREPARED.set(None);
}

pub(super) unsafe fn bind(scene: Ptr, bytes: i32) {
    use crate::graphics::{graphics::bind_uniform, vboringcontainer as ring};
    if bytes != size_of::<ClusterInfo>() as i32 {
        crate::logging::Line::new(ERROR, b"__", b"lighting.rs", line!() as i32)
            .bytes(b"Unexpected ClusterInfo block size ")
            .number(bytes)
            .newline();
        return;
    }
    let frame = ring::frame_ring_frame();
    let binding = PREPARED.with_borrow_mut(|entry| {
        let ready = entry.as_mut().filter(|entry| entry.scene == scene.addr())?;
        if let Some(range) = ready.active(scene.addr(), frame) {
            return Some(range);
        }
        // SAFETY: the caller owns the render thread and has selected a
        // matching shader. Queue a fresh range on the first bind per frame.
        let _zone = crate::graphics::frame_timers::zone(c"Cluster info buffer");
        let block = unsafe { ring::upload(std::slice::from_ref(&ready.data), ring::alignment()) };
        ready.range = Some((frame, block.buffer, block.offset));
        Some((block.buffer, block.offset))
    });
    if let Some((buffer, offset)) = binding {
        unsafe {
            bind_uniform(1, buffer, offset, bytes as u32);
        }
    }
}

struct Frustum {
    view: M,
    projection: M,
    lo: V,
    hi: V,
    info: ClusterInfo,
}

type Invalid = (Status, &'static std::ffi::CStr);

impl Frustum {
    fn camera(&self) -> Camera<'_> {
        Camera {
            view: &self.view,
            projection: &self.projection,
            lo: &self.lo,
            hi: &self.hi,
            near: self.info.near,
            mult: self.info.mult,
            dims: self.info.dims,
        }
    }

    unsafe fn read(
        scene: Ptr,
        start: [f32; 2],
        end: [f32; 2],
        size: [f32; 2],
    ) -> Result<Self, Invalid> {
        let mut proj = [0.; 16];
        let mut view = [0.; 16];
        let mut info = ClusterInfo::default();
        let (near, far, tile, depth);
        unsafe {
            let camera = ffi::active_cameras_get();
            if camera.is_null() {
                return Err((Status::InvalidView, c"camera"));
            }
            ffi::camera_get_proj_matrix(proj.as_mut_ptr().cast(), camera);
            ffi::camera_get_view_matrix(view.as_mut_ptr().cast(), camera);
            near = *ffi::camera_get_near_plane(camera).cast::<f32>();
            far = *ffi::camera_get_far_plane(camera).cast::<f32>();
            tile = *scene.add(SCENE_GRAPH_CLUSTER_SIZE).cast::<u32>();
            depth = *scene.add(SCENE_GRAPH_NUM_Z_CLUSTERS).cast::<u32>();
            info.viewport = ffi::graphics_instance()
                .add(GRAPHICS_VIEWPORT_DIM)
                .cast::<[i32; 4]>()
                .read()
                .map(|x| x as f32);
        }
        if !bounds::invertible(&proj)
            || !near.is_finite()
            || !far.is_finite()
            || near <= bounds::W_MIN
            || far <= near
        {
            return Err((Status::InvalidProjection, c"camera"));
        }
        if !bounds::invertible(&view) {
            return Err((Status::InvalidView, c"camera"));
        }
        unsafe {
            ffi::invert(info.inverse.as_mut_ptr().cast(), proj.as_mut_ptr().cast());
        }
        if !info.inverse.iter().all(|x| x.is_finite()) {
            return Err((Status::InvalidProjection, c"camera inverse"));
        }
        let (projection, lo, hi, dims, mult) =
            layout(start, end, size, tile, depth, near, far, &proj)?;
        info.dims = dims;
        info.near = near;
        info.mult = mult;
        info.width = tile;
        Ok(Self {
            view,
            projection,
            lo,
            hi,
            info,
        })
    }
}

fn remap(scale: V, translation: V) -> M {
    let mut m = transform::identity();
    for i in 0..3 {
        m[i * 5] = scale[i];
        m[i + 12] = translation[i];
    }
    m
}

fn layout(
    start: [f32; 2],
    end: [f32; 2],
    size: [f32; 2],
    tile: u32,
    depth: u32,
    near: f32,
    far: f32,
    proj: &M,
) -> Result<(M, V, V, [u32; 3], f32), Invalid> {
    let invalid = (Status::InvalidGrid, c"camera viewport");
    if tile == 0
        || depth == 0
        || !(0..2).all(|i| {
            size[i] >= 1.0
                && f64::from(size[i]) <= f64::from(u32::MAX - tile)
                && start[i] >= 0.
                && start[i] < end[i]
                && end[i] <= 1.
        })
    {
        return Err(invalid);
    }
    let [w, h] = size.map(|s| s as u32);
    let (x, y) = (w.div_ceil(tile), h.div_ceil(tile));
    if x.checked_mul(y)
        .and_then(|a| a.checked_mul(depth))
        .is_none_or(|n| n > 0xff_ffff)
    {
        return Err(invalid);
    }
    let [left, bottom] = start;
    let [right, top] = end;
    // NDC to the active pane, then pixels and tiles, in engine order.
    let mut m = transform::multiply(&remap([0.5; 3], [0.5; 3]), proj);
    m = transform::multiply(
        &remap([right - left, top - bottom, 1.], [left, bottom, 0.]),
        &m,
    );
    m = transform::multiply(&remap([w as f32, h as f32, 1.], [0.; 3]), &m);
    let scale = 1. / tile as f32;
    m = transform::multiply(&remap([scale, scale, 1.], [0.; 3]), &m);
    if !m.iter().all(|x| x.is_finite()) {
        return Err(invalid);
    }
    let lo = [left * x as f32, bottom * y as f32, -far];
    let hi = [right * x as f32, top * y as f32, 0.];
    let div = (far - near + 1.).ln() / depth as f32;
    let mult = 1. / div;
    if !div.is_finite() || div <= 0. || !mult.is_finite() {
        return Err((Status::InvalidProjection, c"camera depth range"));
    }
    Ok((m, lo, hi, [x, y, depth], mult))
}

impl ViewLighting {
    /// SAFETY: called on the render thread with the scene live and its
    /// camera prepared. All graphics resources belong to this context.
    pub(crate) unsafe fn prepare(
        &mut self,
        scene: Ptr,
        start: [f32; 2],
        end: [f32; 2],
        size: [f32; 2],
    ) {
        clear();
        unsafe {
            if crate::graphics::passes::Pass::SceneGraphPrepareLightsAndDecals.disabled() {
                return;
            }
            let _zone = crate::graphics::frame_timers::gpu_zone(c"PrepareLightsAndDecals");
            let mut frustum = match Frustum::read(scene, start, end, size) {
                Ok(view) => view,
                Err((error, label)) => {
                    anonymous_namespace_log_invalid_cluster_bounds(
                        error as i32,
                        NULL,
                        c_text(label),
                    );
                    return;
                }
            };
            let Some(split) = self.collect(scene, &frustum.camera()) else {
                anonymous_namespace_log_invalid_cluster_bounds(
                    Status::InvalidGrid as i32,
                    NULL,
                    c_text(c"cluster index capacity"),
                );
                return;
            };
            if self.table.clipped > 0 && !self.clipping {
                crate::logging::Line::new(WARNING, b"__", b"lighting.rs", line!() as i32)
                    .bytes(b"Cluster capacity exceeded, clipping oldest contributions: ")
                    .number(self.table.clipped as u64)
                    .newline();
            }
            self.clipping = self.table.clipped > 0;
            let info = &mut frustum.info;
            info.decals = split as u32;
            info.lights = ((self.data.len() - split * 24) / 8) as u32;
            info.light_indices = self.table.light_start;
            info.light_data = info.decals * 6;
            let textures = ffi::textures_instance();
            ffi::textures_update_buffer_texture(
                textures,
                scene.add(SCENE_GRAPH_DECAL_CLUSTER_TEXTURE),
                (self.table.words.len() * 4) as u64,
                self.table.words.as_mut_ptr().cast(),
            );
            if !self.data.is_empty() {
                ffi::textures_update_buffer_texture(
                    textures,
                    scene.add(SCENE_GRAPH_DECAL_DATA_TEXTURE),
                    (self.data.len() * 4) as u64,
                    self.data.as_mut_ptr().cast(),
                );
            }
            PREPARED.set(Some(Prepared {
                scene: scene.addr(),
                data: *info,
                range: None,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_grid_range_expires_on_the_next_frame_or_scene() {
        let cell = Prepared {
            scene: 15,
            data: ClusterInfo::default(),
            range: Some((127, 4, 256)),
        };
        assert_eq!(cell.active(15, 127), Some((4, 256)));
        assert_eq!(cell.active(16, 127), None);
        assert_eq!(cell.active(15, 128), None);
        PREPARED.set(Some(cell));
        clear();
        assert!(PREPARED.with_borrow(Option::is_none));
    }

    #[test]
    fn split_pane_maps_only_its_own_side_of_the_screen() {
        let (m, lo, hi, dims, _) = layout(
            [0.5, 0.0],
            [1., 1.],
            [1024., 640.],
            128,
            16,
            0.1,
            100.,
            &transform::identity(),
        )
        .unwrap();
        assert_eq!(dims, [8, 5, 16]);
        assert_eq!(lo, [4., 0., -100.]);
        assert_eq!(hi, [8., 5., 0.]);
        let mut screen = [0.; 4];
        transform::point(&mut screen, &m, &[-1., -1., -1., 1.]);
        assert_eq!(screen, [4., 0., 0., 1.]);
        transform::point(&mut screen, &m, &[1., 1., 1., 1.]);
        assert_eq!(screen, [8., 5., 1., 1.]);
    }
    #[test]
    fn invalid_or_transient_views_do_not_allocate_a_grid() {
        let pane = |s, t, d| layout([0.; 2], [1.; 2], s, t, d, 0.1, 100., &transform::identity());
        for s in [[f32::NAN, 1.], [1., 0.], [1., f32::INFINITY], [1e8; 2]] {
            assert!(pane(s, 128, 16).is_err());
        }
        assert!(pane([1024.; 2], 0, 16).is_err());
        assert!(pane([1024.; 2], 128, 0).is_err());
        assert!(pane([1024.; 2], 128, u32::MAX).is_err());
        assert_eq!(pane([805., 483.], 128, 16).unwrap().3, [7, 4, 16]);
    }
}
