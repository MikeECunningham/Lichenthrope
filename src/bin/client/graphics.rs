//! Rendering is a consumer of the simulation. No adapter, viewport, lighting
//! history or DLSS setting is included in a save or sent to another peer.
#[cfg(feature = "dlss")]
use bevy::anti_alias::dlss::*;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::prelude::*;
#[cfg(feature = "raytracing")]
use bevy::solari::prelude::*;

pub fn prepare(_app: &mut App) {
    #[cfg(feature = "dlss")]
    _app.insert_resource(DlssProjectId(bevy::asset::uuid::uuid!(
        "ae440f64-380a-4602-97e6-e09862c6df39"
    )));
}

fn enabled(name: &str) -> bool {
    matches!(
        std::env::var(name).as_deref(),
        Ok("1" | "yes" | "true" | "on")
    )
}

#[derive(Resource, Default)]
struct Graphics {
    raytracing: bool,
    taa: bool,
    #[cfg(feature = "dlss")]
    quality: Option<DlssPerfQualityMode>,
}

pub fn install(app: &mut App) {
    let rt = enabled("LICHENTHROPE_RT");
    let dlss = std::env::var("LICHENTHROPE_DLSS")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let options = Graphics {
        raytracing: rt && cfg!(feature = "raytracing"),
        taa: enabled("LICHENTHROPE_TAA"),
        #[cfg(feature = "dlss")]
        quality: match dlss.as_str() {
            "" | "off" | "0" => None,
            "quality" | "1" => Some(DlssPerfQualityMode::Quality),
            "balanced" => Some(DlssPerfQualityMode::Balanced),
            "performance" => Some(DlssPerfQualityMode::Performance),
            "dlaa" => Some(DlssPerfQualityMode::Dlaa),
            "auto" => Some(DlssPerfQualityMode::Auto),
            _ => {
                warn!("Unknown LICHENTHROPE_DLSS mode");
                None
            }
        },
    };
    if rt && !options.raytracing {
        warn!("Ray tracing requested but not compiled. Enable the raytracing Cargo feature.");
    }
    #[cfg(not(feature = "dlss"))]
    if !matches!(dlss.as_str(), "" | "off" | "0") {
        warn!("DLSS requested but not compiled. Enable the dlss Cargo feature.");
    }
    #[cfg(feature = "raytracing")]
    if options.raytracing {
        app.add_plugins(SolariPlugins)
            .add_systems(PreStartup, check_device)
            .add_systems(
                PostUpdate,
                update_instances.run_if(|g: Res<Graphics>| g.raytracing),
            );
    }
    app.insert_resource(options)
        .add_systems(PostUpdate, configure_views);
}

#[cfg(feature = "raytracing")]
fn check_device(
    mut graphics: ResMut<Graphics>,
    device: Res<bevy::render::renderer::RenderDevice>,
    mut method: ResMut<bevy::pbr::DefaultOpaqueRendererMethod>,
) {
    let missing = SolariPlugins::required_wgpu_features().difference(device.features());
    if !missing.is_empty() {
        // SolariLightingPlugin sets the default to deferred even when the
        // device feature check fails. MSAA needs forward rendering.
        method.set_to_forward();
        graphics.raytracing = false;
        warn!("Missing ray tracing features {missing:?}. Using raster lighting.");
    } else {
        info!("Solari hardware ray queries enabled.");
    }
}

// Solari and NGX own an entire camera target.
// Restore conventional lighting for split-screen and reset temporal history
// on a chapter change or replay seek.
#[allow(clippy::too_many_arguments)]
fn configure_views(
    options: Res<Graphics>,
    client: Res<crate::Client>,
    mut commands: Commands,
    views: Query<(Entity, &crate::art::Lens, &Camera)>,
    #[cfg(feature = "raytracing")] mut lights: Query<&mut DirectionalLight>,
    #[cfg(feature = "dlss")] sr: Option<Res<DlssSuperResolutionSupported>>,
    #[cfg(feature = "raytracing")] mut images: ResMut<Assets<Image>>,
    #[cfg(feature = "raytracing")] mut skylight: Local<Option<Handle<Image>>>,
    mut prev: Local<Option<(bool, u32, u64)>>,
) {
    let split = views
        .iter()
        .any(|(_, _, cam)| cam.is_active && cam.viewport.is_some());
    let tick = client.state().tick;
    let old = prev.replace((split, client.revision, tick));
    if old.is_some_and(|(was_split, revision, t)| {
        was_split == split && revision == client.revision && tick >= t && tick - t < 48
    }) {
        return;
    }
    let tracing = options.raytracing && !split;
    #[cfg(feature = "raytracing")]
    if options.raytracing {
        for mut l in &mut lights {
            l.shadow_maps_enabled = !tracing;
        }
    }
    for (entity, lens, _) in &views {
        let mut cam = commands.entity(entity);
        let main = lens.0 == 0 && !split;
        #[cfg(feature = "raytracing")]
        if options.raytracing {
            use bevy::{
                camera::CameraMainTextureUsages,
                core_pipeline::prepass::{DeferredPrepass, DepthPrepass, MotionVectorPrepass},
                render::render_resource::TextureUsages,
            };
            cam.insert((
                Msaa::Off,
                bevy::camera::Hdr,
                DeferredPrepass,
                DepthPrepass,
                MotionVectorPrepass,
                CameraMainTextureUsages::default().with(TextureUsages::STORAGE_BINDING),
            ));
            if main {
                // Solari ignores GlobalAmbientLight. Supply diffuse sky radiance
                // for indirect rays escaping into the environment.
                let map = skylight.get_or_insert_with(|| {
                    use bevy::render::render_resource::{
                        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor,
                        TextureViewDimension,
                    };
                    let mut image = Image::new_fill(
                        Extent3d {
                            width: 4,
                            height: 4,
                            depth_or_array_layers: 6,
                        },
                        TextureDimension::D2,
                        &[192, 215, 243, 255],
                        TextureFormat::Rgba8UnormSrgb,
                        bevy::asset::RenderAssetUsages::RENDER_WORLD,
                    );
                    image.texture_view_descriptor = Some(TextureViewDescriptor {
                        dimension: Some(TextureViewDimension::Cube),
                        ..default()
                    });
                    images.add(image)
                });
                cam.insert(bevy::light::Skybox {
                    image: Some(map.clone()),
                    brightness: 4800.,
                    ..default()
                });
                cam.insert(bevy::light::EnvironmentMapLight {
                    diffuse_map: map.clone(),
                    specular_map: map.clone(),
                    intensity: 5200.,
                    ..default()
                });
                cam.insert(SolariLighting {
                    restir: true,
                    max_bounces: 2,
                    ..default()
                });
            } else {
                cam.remove::<(
                    SolariLighting,
                    bevy::light::EnvironmentMapLight,
                    bevy::light::Skybox,
                )>();
            }
        }
        #[cfg(feature = "dlss")]
        if let Some(quality) = options.quality {
            // A driver may advertise Ray Reconstruction without a compatible
            // dlssd library. Use the independently supported SR feature even
            // with Solari so its startup never depends on that second runtime.
            if main && sr.is_some() {
                cam.insert((
                    Msaa::Off,
                    Dlss::<DlssSuperResolutionFeature> {
                        perf_quality_mode: quality,
                        reset: true,
                        ..default()
                    },
                ));
                info!("DLSS Super Resolution enabled");
                continue;
            } else {
                cam.remove::<Dlss<DlssSuperResolutionFeature>>();
                if main {
                    warn!(
                        "Requested NGX feature is unavailable. Falling back to temporal antialiasing."
                    );
                }
            }
        }
        #[cfg(feature = "dlss")]
        let upscaler_requested = options.quality.is_some();
        #[cfg(not(feature = "dlss"))]
        let upscaler_requested = false;
        if main && (options.taa || tracing || upscaler_requested) {
            cam.insert((Msaa::Off, TemporalAntiAliasing::default()));
        } else if options.taa || tracing || upscaler_requested || options.raytracing {
            cam.remove::<(
                TemporalAntiAliasing,
                bevy::render::camera::TemporalJitter,
                bevy::render::camera::MipBias,
            )>();
        }
    }
}

#[cfg(feature = "raytracing")]
#[allow(clippy::type_complexity)]
fn update_instances(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    changes: Query<
        (
            Entity,
            &Mesh3d,
            &Visibility,
            Option<&MeshMaterial3d<StandardMaterial>>,
            Has<crate::scene::Dome>,
            Has<bevy::light::NotShadowCaster>,
        ),
        (
            Or<(Changed<Mesh3d>, Changed<Visibility>)>,
            Without<crate::objectives::Beacon>,
        ),
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    use bevy::mesh::Indices;
    for (entity, shape, visible, material, sky, no_shadows) in &changes {
        let mut cmd = commands.entity(entity);
        // A sky dome in the acceleration structure blocks every sunlight
        // ray. Render unlit backdrops separately from the deferred pass.
        if sky && let Some(mut material) = material.and_then(|m| materials.get_mut(&m.0)) {
            // Transparent draw order places the unlit dome after the RT pass.
            material.alpha_mode = AlphaMode::Blend;
            // The unlit sky is exposed in HDR alongside daylight in cd/m².
            material.base_color = Color::linear_rgb(4200., 4200., 4200.);
        }
        if *visible == Visibility::Hidden || no_shadows {
            cmd.remove::<RaytracingMesh3d>();
            continue;
        }
        let Some(source) = meshes.get(&shape.0) else {
            continue;
        };
        let has_color = source.contains_attribute(Mesh::ATTRIBUTE_COLOR);
        if !has_color
            && source.contains_attribute(Mesh::ATTRIBUTE_TANGENT)
            && source.contains_attribute(Mesh::ATTRIBUTE_UV_0)
            && matches!(source.indices(), Some(Indices::U32(_)))
        {
            cmd.insert(RaytracingMesh3d(shape.0.clone()));
            continue;
        }
        // Solari expects a fixed 48-byte vertex layout. Keep the original
        // color stream for rasterized G-buffer surface albedo, and upload a
        // separate tracing proxy only for the vertex-colored terrain batch.
        let handle = if has_color {
            let proxy = source.clone();
            meshes.add(proxy)
        } else {
            shape.0.clone()
        };
        let mut m = meshes.get_mut(&handle).unwrap();
        m.remove_attribute(Mesh::ATTRIBUTE_COLOR);
        let n = m.count_vertices();
        if !m.contains_attribute(Mesh::ATTRIBUTE_UV_0) {
            m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; n]);
        }
        if !m.contains_attribute(Mesh::ATTRIBUTE_TANGENT) {
            // None of the procedural materials has a normal map.
            m.insert_attribute(Mesh::ATTRIBUTE_TANGENT, vec![[1.0f32, 0., 0., 1.]; n]);
        }
        match m.indices() {
            Some(Indices::U32(_)) => {}
            Some(indices) => {
                let data = indices.iter().map(|i| i as u32).collect();
                m.insert_indices(Indices::U32(data));
            }
            None => m.insert_indices(Indices::U32((0..n as u32).collect())),
        }
        m.enable_raytracing = true;
        cmd.insert(RaytracingMesh3d(handle));
    }
}
