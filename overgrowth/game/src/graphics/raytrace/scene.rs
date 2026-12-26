//! Extract a ray query scene from the same display state as the depth pass.
//! The temporary model/texture references cannot outlive this function.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::graphics::transform::identity;
use crate::movement::{Quaternion, Vec3};
use crate::quaternions::{lich_q_product, lich_q_to_mat4};
use std::collections::HashMap;
use vk_rt::{Extract, PlantPose, Surface};

#[derive(Default)]
pub(super) struct Scene {
    materials: HashMap<Vec<u8>, Shader>,
    boxes: HashMap<i32, (V, V)>,
    grass: Vec<M>,
    pub emitters: Vec<Emitter>,
}
pub(super) struct Emitter {
    pub transform: M,
    pub inverse: M,
    pub min: V,
    pub max: V,
}
#[derive(Clone, Copy)]
struct Shader {
    invisible: bool,
    alpha: bool,
    metal: bool,
    plant: bool,
    waterfall: bool,
    scroll: f32,
    emission: f32,
}
impl Shader {
    fn parse(name: &[u8]) -> Self {
        let name = String::from_utf8_lossy(name);
        let tag = |s| name.contains(s);
        Self {
            invisible: tag("#INVISIBLE"),
            alpha: tag("#ALPHA"),
            metal: tag("#METALNESS_PBR"),
            plant: tag("#PLANT"),
            waterfall: tag("#WATERFALL"),
            scroll: if tag("#SCROLL_VERY_SLOW") {
                0.2
            } else if tag("#SCROLL_SLOW") {
                0.3
            } else if tag("#SCROLL_FAST") {
                3.
            } else if tag("#SCROLL_MEDIUM") {
                1.
            } else {
                0.
            },
            emission: if tag("#MAGMA_FLOOR") {
                4.
            } else if tag("#MAGMA_FLOW") {
                0.8
            } else if tag("#GLOW") {
                5.
            } else if tag("#EMISSIVE") {
                1.
            } else {
                0.
            },
        }
    }
}
fn bounds(vertices: &[f32]) -> (V, V) {
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for v in vertices.chunks_exact(3) {
        for k in 0..3 {
            min[k] = min[k].min(v[k]);
            max[k] = max[k].max(v[k])
        }
    }
    (min, max)
}

unsafe fn asset_texture(asset: Ptr) -> u32 {
    unsafe {
        if ffi::asset_ref_valid(asset) {
            ffi::textures_return_texture(ffi::textures_instance(), asset)
        } else {
            0
        }
    }
}
unsafe fn first_texture(list: Ptr) -> u32 {
    unsafe {
        let v = view::elements::<16>(list);
        if v.is_empty() {
            0
        } else {
            asset_texture(v.first)
        }
    }
}
unsafe fn visible(obj: Ptr) -> bool {
    unsafe { !obj.is_null() && obj.add(OBJECT_ENABLED).cast::<bool>().read() }
}
unsafe fn plant_pose(obj: Ptr, s: Surface, time: f32, plant: Ptr, active: bool) -> PlantPose {
    unsafe {
        let radius = obj.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>().read();
        let mut q = ffi::object_get_rotation(obj).cast::<Quaternion>().read();
        let mut shake = 0.;
        if !plant.is_null() {
            if active {
                let mut bend = q;
                ffi::plant_component_get_quaternion((&raw mut bend).cast(), plant, radius);
                q = lich_q_product(&bend, &q, true);
            }
            if obj.add(ENV_OBJECT_ATTACHED).cast::<Ptr>().read().is_null() {
                shake = ffi::plant_component_get_plant_shake(plant, radius);
            }
        }
        let scale = ffi::object_get_scale(obj).cast::<V>().read();
        let translation = ffi::object_get_translation(obj).cast::<V>().read();
        let mut transform = identity();
        lich_q_to_mat4(&q, &mut transform);
        for c in 0..3 {
            for r in 0..3 {
                transform[c * 4 + r] *= scale[c]
            }
            transform[12 + c] = translation[c];
        }
        let Vec3(x, y, z) = q.axis;
        PlantPose {
            transform,
            scale,
            translation,
            rotation: [x, y, z, q.w],
            time,
            shake,
            scroll: s.scroll,
            waterfall: s.waterfall,
        }
    }
}
impl Scene {
    pub fn reset(&mut self) {
        self.boxes.clear();
        self.materials.clear();
    }
    unsafe fn environment(
        &mut self,
        out: &mut Extract<'_>,
        models: Ptr,
        env: &[Ptr],
        eye: V,
        blend: bool,
        time: f32,
    ) {
        unsafe {
            let range = float("rt_plant_range").max(0.);
            // Shadow and AO rays sample cutouts, but opaque color and tint
            // are read only by reflections and indirect light.
            let color = boolean("rt_reflections") || boolean("rt_gi");
            static CHECK: std::sync::LazyLock<bool> =
                std::sync::LazyLock::new(|| std::env::var_os("LICH_CHECK_CULLING").is_some());
            let mut last_shader: Option<(Ptr, Shader)> = None;
            for &obj in env {
                if !visible(obj)
                    || obj.add(OBJECT_TRANSPARENT).cast::<bool>().read()
                    || !ffi::asset_ref_valid(obj.add(ENV_OBJECT_OFR))
                {
                    continue;
                }
                let file = ffi::asset_ref_get(obj.add(ENV_OBJECT_OFR));
                // Shadows and reflections can come from behind the camera.
                // Reject out-of-range LODs before preparing their materials.
                let center = obj.add(ENV_OBJECT_SPHERE_CENTER).cast::<V>().read();
                let radius = obj.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>().read();
                let limits = crate::asset::asset::objectfile::draw_range(file);
                if !crate::main::scenegraph::meshes::in_draw_range(
                    eye,
                    center,
                    radius,
                    limits.map(|d| d * d),
                    blend,
                ) {
                    continue;
                }
                let shader = match last_shader {
                    Some((prev, shader)) if prev == file => shader,
                    _ => {
                        let key = crate::text::bytes(file.add(OBJECT_FILE_SHADER_NAME));
                        let shader = match self.materials.get(key) {
                            Some(&s) => s,
                            None => {
                                let s = Shader::parse(key);
                                self.materials.insert(key.to_vec(), s);
                                s
                            }
                        };
                        last_shader = Some((file, shader));
                        shader
                    }
                };
                if shader.invisible {
                    continue;
                }
                let texture = if shader.alpha || color {
                    first_texture(obj.add(ENV_OBJECT_TEXTURE_REF))
                } else {
                    0
                };
                if shader.alpha && texture == 0 {
                    continue;
                }
                let mut surface = Surface {
                    texture,
                    alpha_tested: shader.alpha,
                    scroll: shader.scroll,
                    double_sided: file.add(OBJECT_FILE_DOUBLE_SIDED).cast::<bool>().read(),
                    waterfall: shader.waterfall,
                    emission: shader.emission,
                    emitter: shader.emission > 0.,
                    ..Surface::default()
                };
                if color && !shader.alpha {
                    surface.tint = crate::objects::envobject::env_object_get_display_tint(obj).0;
                    if !shader.metal {
                        surface.tint_mask = first_texture(obj.add(ENV_OBJECT_NORMAL_TEXTURE_REF))
                    }
                }
                let id = obj.add(ENV_OBJECT_MODEL_ID).cast::<i32>().read();
                let model = ffi::models_get_model(models, id);
                if model.is_null() {
                    continue;
                }
                let transform = ffi::object_get_transform(obj).cast::<M>().read();
                if surface.emitter {
                    let (min, max) = *self.boxes.entry(id).or_insert_with(|| {
                        bounds(view::elements::<4>(model.add(MODEL_VERTICES)).read_slice())
                    });
                    self.emitters.push(Emitter {
                        transform,
                        inverse: inverse(&transform),
                        min,
                        max,
                    });
                }
                if shader.plant || shader.waterfall {
                    let deform = distance(eye, center) - radius < range;
                    let plant = obj.add(ENV_OBJECT_PLANT_COMPONENT).cast::<Ptr>().read();
                    let active = !plant.is_null() && ffi::plant_component_is_active(plant);
                    // Close foliage gets wind deformation. A bent plant keeps
                    // its individual pose even beyond the wind distance.
                    if deform || active {
                        let pose = plant_pose(obj, surface, time, plant, active);
                        out.plant(obj, model, &pose, surface, deform);
                        continue;
                    }
                    if *CHECK {
                        assert_eq!(
                            transform,
                            plant_pose(obj, surface, time, plant, false).transform
                        );
                    }
                    surface.double_sided = true;
                }
                out.mesh(model, &transform, surface);
            }
        }
    }

    unsafe fn details(
        &mut self,
        out: &mut Extract<'_>,
        models: Ptr,
        terrains: &[Ptr],
        env: &[Ptr],
        eye: V,
        cam: Ptr,
    ) {
        unsafe {
            let range = raytrace_grass_range();
            let mut remaining = integer("rt_grass_max").max(0) as usize;
            let fov_scale = (90. / ffi::camera_get_fov(cam).cast::<f32>().read()).min(3.);
            let mut add = |dos: Ptr| {
                if remaining == 0 || dos.is_null() {
                    return;
                }
                let id = ffi::detail_object_surface_detail_model_id(dos);
                let poses = view::elements::<64>(ffi::detail_object_surface_drawn_transforms(dos))
                    .read_slice::<M>();
                let instances =
                    view::elements::<16>(ffi::detail_object_surface_drawn_instances(dos))
                        .read_slice::<Detail>();
                if id < 0 || poses.is_empty() || poses.len() != instances.len() {
                    return;
                }
                let color = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let texture = color.create(|dst| {
                    ffi::detail_object_surface_color_texture(dst, dos);
                });
                if !ffi::texture_ref_valid(texture) {
                    return;
                }
                let max_dist = (ffi::detail_object_surface_view_dist(dos) * fov_scale).max(0.01);
                let height = ffi::detail_object_surface_batch_height(dos);
                self.grass.clear();
                for (&pose, inst) in poses.iter().zip(instances) {
                    let d = distance([pose[12], pose[13], pose[14]], eye);
                    if d > range {
                        continue;
                    }
                    let mut t = pose;
                    t[13] -= inst.embed.max(d / max_dist) * height * inst.height;
                    self.grass.push(t);
                    if self.grass.len() == remaining {
                        break;
                    }
                }
                if self.grass.is_empty() {
                    return;
                }
                let surface = Surface {
                    texture: ffi::textures_return_texture_2(ffi::textures_instance(), texture),
                    alpha_tested: true,
                    double_sided: true,
                    grass: true,
                    ..Surface::default()
                };
                out.instances(
                    ffi::models_get_model(models, id),
                    &self.grass,
                    surface,
                    true,
                );
                remaining -= self.grass.len();
            };
            for &terrain in terrains {
                view::list::visit(terrain.add(TERRAIN_DETAIL_OBJECT_SURFACES), |p| {
                    add(p.cast::<Ptr>().read())
                });
            }
            for &obj in env {
                if visible(obj) && ffi::env_object_has_detail_object_surfaces(obj) {
                    for &dos in pointers(ffi::env_object_detail_object_surfaces(obj)) {
                        add(dos)
                    }
                }
            }
        }
    }

    pub unsafe fn gather(&mut self, scene: Ptr, cam: Ptr, eye: V, time: f32) {
        self.emitters.clear();
        unsafe {
            let models = ffi::models_instance();
            let env = pointers(scene.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES));
            let blend = crate::main::scenegraph::generated_scenery(scene)
                && boolean("custom_level_shaders");
            vk_rt::extract(|out| {
                self.environment(out, models, env, eye, blend, time);
                let mut terrains = smallvec::SmallVec::<[Ptr; 1]>::new();
                for &obj in pointers(scene.add(SCENE_GRAPH_OBJECTS)) {
                    if !visible(obj) {
                        continue;
                    }
                    match ffi::object_get_type(obj) as u32 {
                        TERRAIN_TYPE => {
                            let src = obj.add(TERRAIN_OBJECT_TERRAIN);
                            terrains.push(src);
                            let model = ffi::terrain_object_get_model(obj);
                            if !model.is_null() {
                                let texture = asset_texture(src.add(TERRAIN_COLOR_TEXTURE_REF));
                                out.mesh(
                                    model,
                                    &identity(),
                                    Surface {
                                        texture,
                                        ..Surface::default()
                                    },
                                );
                            }
                        }
                        ITEM_OBJECT => {
                            let mut t = identity();
                            ffi::item_object_get_transform((&raw mut t).cast(), obj);
                            let color = ffi::item_object_color_texture_ref(obj);
                            let texture = if ffi::texture_ref_valid(color) {
                                ffi::textures_return_texture_2(ffi::textures_instance(), color)
                            } else {
                                0
                            };
                            let model =
                                ffi::models_get_model(models, ffi::item_object_model_id(obj));
                            out.mesh(
                                model,
                                &t,
                                Surface {
                                    texture,
                                    ..Surface::default()
                                },
                            );
                        }
                        _ => (),
                    }
                }
                if boolean("rt_grass") {
                    self.details(out, models, &terrains, env, eye, cam)
                }
                for &obj in pointers(scene.add(SCENE_GRAPH_MOVEMENT_OBJECTS)) {
                    if !visible(obj) {
                        continue;
                    }
                    let rig = ffi::movement_object_rigged_object(obj);
                    if rig.is_null() {
                        continue;
                    }
                    let mut bones =
                        view::elements::<64>(rig.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                            .read_slice::<M>();
                    if rig.add(RIGGED_OBJECT_NETWORK_PROXY).cast::<bool>().read() {
                        let remote = view::elements::<64>(
                            rig.add(RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES),
                        )
                        .read_slice::<M>();
                        if remote.len() == bones.len() {
                            bones = remote
                        }
                    }
                    let ids = rig.add(RIGGED_OBJECT_MODEL_ID).cast::<[i32; 4]>().read();
                    let lod = rig.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>().read() as usize;
                    let lod = if lod < ids.len() && ids[lod] != -1 {
                        lod
                    } else {
                        0
                    };
                    let id = ids[lod];
                    if id != -1 && !bones.is_empty() {
                        out.actor(
                            rig,
                            ffi::models_get_model(models, id),
                            crate::objects::riggedobject::skin::positions(rig, lod),
                            bones,
                            asset_texture(rig.add(RIGGED_OBJECT_TEXTURE_REF)),
                        );
                    }
                }
            });
        }
    }
}
#[repr(C)]
struct Detail {
    _tint: [u8; 8],
    embed: f32,
    height: f32,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shader_tags_are_combined_and_emission_has_priority() {
        let s = Shader::parse(b"env #PLANT #ALPHA #SCROLL_VERY_SLOW #GLOW #MAGMA_FLOW");
        assert!(s.plant && s.alpha && !s.waterfall);
        assert_eq!((s.scroll, s.emission), (0.2, 0.8));
        assert_eq!(Surface::default().tint, [1.; 3]);
    }
}
