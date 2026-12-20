//! Presentation-only import of installed Overgrowth scenery. Reuse mesh and
//! texture handles across all instances of the same source in a scene.
use super::{art::Still, world};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use lichenthrope::{
    model::{Arena, M},
    scenery::{AssetsForLevel as Source, asset},
};
use quick_xml::{Reader, events::Event};
use std::{
    collections::BTreeMap,
    f32::consts::{PI, TAU},
    path::Path,
};

fn field<'a>(s: &'a str, tag: &str) -> Option<&'a str> {
    let x = s
        .split_once(&format!("<{tag}>"))?
        .1
        .split_once(&format!("</{tag}>"))?
        .0
        .trim();
    (!x.is_empty()).then_some(x)
}
/// Some retail and Workshop materials ship only in their GPU-compressed
/// form. Use the authored source where present, then decode the DDS locally.
pub fn decode(src: &Source, key: &str) -> Option<::image::DynamicImage> {
    src.get(key)
        .and_then(|file| ::image::open(file).ok())
        .or_else(|| {
            let file = src.get(&format!("{key}_converted.dds"))?;
            ::image::open(file).ok()
        })
}
fn read_image(src: &Source, key: &str, cap: u32, srgb: bool) -> Option<Image> {
    let mut img = decode(src, key)?;
    if img.width().max(img.height()) > cap {
        img = img.thumbnail(cap, cap)
    }
    let mut tex = Image::from_dynamic(img, srgb, RenderAssetUsages::default());
    tex.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    Some(tex)
}
pub fn texture(images: &mut Assets<Image>, key: &str) -> Option<Handle<Image>> {
    Some(images.add(read_image(&Source::default(), key, 2048, true)?))
}
fn surface(
    positions: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    indices: Vec<u32>,
    normals: Vec<[f32; 3]>,
) -> Mesh {
    let n = positions.len();
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(indices));
    if normals.len() == n {
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    } else {
        m.compute_smooth_normals()
    }
    let _ = m.generate_tangents();
    m
}
pub fn obj(path: &Path, center: bool) -> Option<Mesh> {
    if path.extension()?.to_str()?.to_lowercase() != "obj" {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let (models, _) = tobj::load_obj_buf(
        &mut std::io::BufReader::new(file),
        &tobj::LoadOptions {
            triangulate: true,
            single_index: true,
            ignore_points: true,
            ignore_lines: true,
        },
        |_| Ok(Default::default()),
    )
    .ok()?;
    let (mut verts, mut normals, mut uv, mut idx) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for part in models {
        let mesh = part.mesh;
        let base = verts.len() as u32;
        for (k, p) in mesh.positions.as_chunks::<3>().0.iter().enumerate() {
            let v = Vec3::from_slice(p);
            if !v.is_finite() {
                return None;
            }
            lo = lo.min(v);
            hi = hi.max(v);
            verts.push(v);
            uv.push(
                mesh.texcoords
                    .get(k * 2..k * 2 + 2)
                    .map_or([0., 0.], |t| [t[0], 1. - t[1]]),
            );
        }
        normals.extend(mesh.normals.as_chunks::<3>().0.iter().copied());
        idx.extend(mesh.indices.into_iter().map(|i| i + base));
    }
    if idx.is_empty() {
        return None;
    }
    let mid = if center { (lo + hi) * 0.5 } else { Vec3::ZERO };
    let positions = verts.into_iter().map(|p| (p - mid).to_array()).collect();
    Some(surface(positions, uv, idx, normals))
}
struct Raw {
    text: String,
    mesh: Mesh,
    albedo: String,
    normal: String,
    cutout: bool,
}
fn raw(src: &Source, key: &str) -> Option<Raw> {
    let text = std::fs::read_to_string(src.get(key)?).ok()?;
    if text.contains("invisible") || key.to_lowercase().contains("invisible") {
        return None;
    }
    let mesh = obj(&src.get(field(&text, "Model")?)?, true)?;
    Some(Raw {
        mesh,
        albedo: field(&text, "ColorMap").unwrap_or("").into(),
        normal: field(&text, "NormalMap").unwrap_or("").into(),
        cutout: text.contains("ALPHA") || key.contains("/Plants/") || key.contains("/fans/"),
        text,
    })
}
pub fn model(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    object: &str,
) -> Option<(Handle<Mesh>, Handle<StandardMaterial>)> {
    let raw = raw(&Source::default(), object)?;
    let mat = materials.add(StandardMaterial {
        base_color_texture: texture(images, &raw.albedo),
        normal_map_texture: read_image(&Source::default(), &raw.normal, 1024, false)
            .map(|t| images.add(t)),
        cull_mode: None,
        ..default()
    });
    Some((meshes.add(raw.mesh), mat))
}
fn land(src: &Source, text: &str, center: Vec3, extent: Vec3) -> Option<Mesh> {
    let filename = field(text, "Heightmap")?;
    if filename.eq_ignore_ascii_case("Data/Textures/black.tga") {
        return None;
    }
    let pixels = ::image::open(src.get(filename)?).ok()?.into_luma16();
    let (w, h) = pixels.dimensions();
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    // Near field at original physics sample spacing, horizon more sparsely sampled.
    let axis = |c: f32, span: f32| -> Vec<i32> {
        (-512..=511)
            .filter(|&k| {
                (k - c as i32).abs() < 100.max(span as i32 + 8)
                    || k % 5 == 0
                    || k == -512
                    || k == 511
            })
            .collect()
    };
    let xs = axis(center.x, extent.x);
    let zs = axis(center.z, extent.z);
    for (j, &z) in zs.iter().enumerate() {
        for (i, &x) in xs.iter().enumerate() {
            let u = (x + 512) as f32 / 1024.;
            let v = (511 - z) as f32 / 1024.;
            // Albedo and weight maps use negative Z. Height samples
            // instead use the gameplay importer's native row order.
            let (col, row) = lichenthrope::import::heightmap_texel(x, z, w, h);
            let y = pixels.get_pixel(col, row).0[0] as f32 / 160. - 140.;
            let k = pos.len() as u32;
            pos.push([x as f32, y, z as f32]);
            uv.push([u, v]);
            if i + 1 < xs.len() && j + 1 < zs.len() {
                let b = k + xs.len() as u32;
                idx.extend([k, b, k + 1, k + 1, b, b + 1]);
            }
        }
    }
    // Avoid two full passes of MikkTSpace over this grid. Its U axis is
    // aligned with world X by construction, and V with negative world Z.
    Some(height_surface(pos, uv, idx, Vec::new()))
}
fn height_surface(
    positions: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    indices: Vec<u32>,
    normals: Vec<[f32; 3]>,
) -> Mesh {
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(indices));
    if normals.is_empty() {
        m.compute_smooth_normals();
    } else {
        let tangents: Vec<_> = normals
            .iter()
            .map(|&n| {
                Vec3::from_array(n)
                    .cross(Vec3::Z)
                    .try_normalize()
                    .unwrap_or(Vec3::X)
                    .extend(1.)
                    .to_array()
            })
            .collect();
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        m.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
    }
    m
}
#[derive(Component)]
pub(super) struct Sun;
#[derive(Component)]
pub(super) struct Dome;
#[derive(Component)]
pub(super) struct Weather {
    direction: Vec3,
    light: Color,
    haze: Color,
    distance: f32,
    rotation: f32,
    tint: Vec3,
}

fn weather(text: &str) -> Weather {
    let mut direction = Vec3::new(5., 21., 8.);
    let mut distance = 1.;
    let mut rotation = 0.;
    let mut tint = Vec3::ONE;
    let mut brightness = 1.;
    // Only read the environment settings before the actors. A script or a
    // decoration can define parameters with the same names.
    let mut xml = Reader::from_str(text.split("<ActorObjects").next().unwrap_or(text));
    while let Ok(event) = xml.read_event() {
        match event {
            Event::Start(t) | Event::Empty(t) => {
                let attr = |key: &str| {
                    t.try_get_attribute(key)
                        .ok()
                        .flatten()
                        .and_then(|a| String::from_utf8(a.value.into_owned()).ok())
                };
                let number = |v: &str| v.trim().parse::<f32>().ok().filter(|n| n.is_finite());
                if t.name().as_ref() == b"RayToSun" {
                    let d = Vec3::from_array(
                        ["r0", "r1", "r2"]
                            .map(|k| attr(k).as_deref().and_then(number).unwrap_or(0.)),
                    );
                    if let Some(d) = d.try_normalize() {
                        direction = Vec3::new(d.x, d.y.max(0.15), d.z);
                    }
                } else if t.name().as_ref() == b"parameter"
                    && let Some(v) = attr("val")
                {
                    match attr("name").as_deref() {
                        Some("Sky Rotation") => rotation = number(&v).unwrap_or(0.).to_radians(),
                        Some("Fog amount") => distance = number(&v).unwrap_or(1.).clamp(0.3, 4.),
                        Some("Sky Brightness") => {
                            brightness = number(&v).unwrap_or(1.).clamp(0.25, 4.)
                        }
                        Some("Sky Tint") => {
                            let mut channels = v.split(',').filter_map(number);
                            if let (Some(r), Some(g), Some(b)) =
                                (channels.next(), channels.next(), channels.next())
                            {
                                tint =
                                    (Vec3::new(r, g, b) / 255.).clamp(Vec3::splat(0.05), Vec3::ONE)
                            }
                        }
                        _ => {}
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let cast = tint.lerp(Vec3::ONE, 0.3);
    let light = cast * Vec3::new(1., 0.945, 0.85);
    let haze = (Vec3::new(0.73, 0.8, 0.87) * cast.lerp(Vec3::ONE, 0.42) * brightness.sqrt())
        .min(Vec3::ONE);
    Weather {
        direction,
        rotation,
        distance: 285. / distance.sqrt(),
        haze: Color::srgb(haze.x, haze.y, haze.z),
        light: Color::srgb(light.x, light.y, light.z),
        tint: cast * brightness.sqrt(),
    }
}

pub(super) fn lighting(
    added: Query<&Weather, Added<Weather>>,
    mut lenses: Query<&mut DistanceFog>,
    mut sunlight: Query<(&mut Transform, &mut DirectionalLight), With<Sun>>,
    mut clear: ResMut<ClearColor>,
) {
    for w in &added {
        clear.0 = w.haze;
        for mut lens in &mut lenses {
            lens.color = w.haze;
            lens.falloff = FogFalloff::Linear {
                start: 24.,
                end: w.distance,
            };
        }
        for (mut t, mut l) in &mut sunlight {
            *t = Transform::from_translation(w.direction).looking_at(Vec3::ZERO, Vec3::Y);
            l.color = w.light;
        }
    }
}

/// Join the authored skydome and the camera fog at grazing angles. The dome
/// has a radius of 880m and its equator lies 85% down the installed texture.
fn sky_texture(src: &Source, key: &str, w: &Weather) -> Option<Image> {
    let mut texture = read_image(src, key, 2048, true)?;
    let h = texture.height() as usize;
    let width = texture.width() as usize;
    let color = w.haze.to_srgba();
    let haze = [color.red, color.green, color.blue];
    if let Some(pixels) = &mut texture.data
        && pixels.len() == h * width * 4
    {
        for (y, row) in pixels.chunks_exact_mut(width * 4).enumerate() {
            let top = (0.85 - y as f32 / h as f32 - 0.015).clamp(0., 0.20) / 0.20;
            let mix = top * top * (3. - 2. * top);
            for px in row.as_chunks_mut::<4>().0 {
                for k in 0..3 {
                    px[k] = (px[k] as f32 * w.tint[k] * mix + 255. * haze[k] * (1. - mix)).round()
                        as u8;
                }
            }
        }
    }
    Some(texture)
}
fn sky() -> Mesh {
    let mut pos = vec![];
    let mut uv = vec![];
    let mut idx = vec![];
    for j in 0..=24 {
        let t = j as f32 / 24.;
        let (y, r) = ((t - 0.15) * PI * 0.59).sin_cos();
        for i in 0..=80 {
            let u = i as f32 / 80.;
            let (x, z) = (TAU * u).sin_cos();
            let k = pos.len() as u32;
            pos.push([x * r * 880., y * 880., z * r * 880.]);
            uv.push([u, 0.998 - t * 0.996]);
            if j < 24 && i < 80 {
                idx.extend([k, k + 81, k + 1, k + 1, k + 81, k + 82]);
            }
        }
    }
    surface(pos, uv, idx, vec![])
}
pub fn spawn(
    c: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    a: &Arena,
) -> bool {
    use rayon::prelude::*;
    let Some(path) = asset(&a.source) else {
        return false;
    };
    let src = Source::new(&path);
    water(c, meshes, materials, images, a, &src);
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    // Scripted campaigns can span several collision windows. Keep the
    // full route in the terrain's near field and include distant encounters.
    let start = world(a.spawn(1));
    let (lo, hi) = a.blocks.iter().fold((start, start), |(lo, hi), b| {
        (lo.min(world(b.min)), hi.max(world(b.max)))
    });
    let center = 0.5 * (lo + hi);
    let extent = 0.5 * (hi - lo);
    let light = weather(&text);
    if let Some(tex) = field(&text, "DomeTexture")
        .and_then(|key| sky_texture(&src, key, &light).map(|t| images.add(t)))
    {
        c.spawn((
            Still,
            NotShadowCaster,
            Dome,
            Mesh3d(meshes.add(sky())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(tex),
                unlit: true,
                fog_enabled: false,
                cull_mode: None,
                ..default()
            })),
            Transform::from_translation(center)
                .with_rotation(Quat::from_rotation_y(light.rotation)),
        ));
    }
    c.spawn((Still, light));
    let mut instances = BTreeMap::<String, Vec<(Transform, [u8; 3])>>::new();
    let mut xml = Reader::from_str(&text);
    while let Ok(event) = xml.read_event() {
        match event {
            Event::Start(t) | Event::Empty(t) if t.name().as_ref() == b"EnvObject" => {
                let Some((pos, basis)) = lichenthrope::import::placement(&t) else {
                    continue;
                };
                let Some(key) = t.try_get_attribute("type_file").ok().flatten() else {
                    continue;
                };
                let file = String::from_utf8_lossy(&key.value).to_string();
                let p = world(pos);
                if ((p - center).abs() - extent).max(Vec3::ZERO).length()
                    > if file.contains("/Plants/") { 65. } else { 190. }
                {
                    continue;
                }
                let axes = basis.map(|row| Vec3::from_array(row.map(|v| v as f32 / M as f32)));
                let matrix = Mat3::from_cols(axes[0], axes[1], axes[2]).transpose();
                if matrix.determinant().abs() < 1e-10 {
                    continue;
                }
                let tf = Transform::from_matrix(Mat4::from_mat3_translation(matrix, p));
                let tint = ["color_r", "color_g", "color_b"].map(|k| {
                    t.try_get_attribute(k)
                        .ok()
                        .flatten()
                        .and_then(|v| std::str::from_utf8(&v.value).ok()?.parse::<f32>().ok())
                        .map_or(255, |f| (f * 255.) as u8)
                });
                instances.entry(file).or_default().push((tf, tint));
            }
            Event::Eof => break,
            _ => {}
        }
    }
    for piece in &a.placements {
        let axes = piece
            .basis
            .map(|row| Vec3::from_array(row.map(|v| v as f32 / M as f32)));
        let matrix = Mat3::from_cols(axes[0], axes[1], axes[2]).transpose();
        if matrix.determinant().abs() > 1e-10 {
            let tf = Transform::from_matrix(Mat4::from_mat3_translation(matrix, world(piece.pos)));
            instances
                .entry(piece.asset.clone())
                .or_default()
                .push((tf, [255; 3]));
        }
    }
    let raw_items: Vec<_> = instances
        .into_par_iter()
        .filter_map(|(key, instances)| Some((raw(&src, &key)?, instances)))
        .collect();
    let mut keys = BTreeMap::<(String, bool), u32>::new();
    for (object, _) in &raw_items {
        keys.insert((object.albedo.clone(), true), 1024);
        keys.insert((object.normal.clone(), false), 512);
    }
    let textures: Vec<_> = keys
        .into_par_iter()
        .filter_map(|((key, srgb), cap)| {
            Some(((key.clone(), srgb), read_image(&src, &key, cap, srgb)?))
        })
        .collect();
    let textures: BTreeMap<_, _> = textures
        .into_iter()
        .map(|(k, v)| (k, images.add(v)))
        .collect();
    let mut count = 0;
    for (mut object, instances) in raw_items {
        if object.text.contains("<DetailMaps>")
            && let Some((floor, mut mat, color, normal)) =
                floor_detail(&src, &mut object, instances[0].0.scale.abs())
        {
            mat.base_color_texture = Some(images.add(color));
            mat.normal_map_texture = normal.map(|n| images.add(n));
            let material = materials.add(mat);
            let patch = meshes.add(floor);
            info!("Tiled floor detail for {}", object.albedo);
            for &(tf, _) in &instances {
                c.spawn((
                    Still,
                    Mesh3d(patch.clone()),
                    MeshMaterial3d(material.clone()),
                    tf,
                ));
                count += 1;
            }
        }
        let shape = meshes.add(object.mesh);
        let mut tints = BTreeMap::new();
        for (tf, color) in instances {
            let material = tints.entry(color).or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::linear_rgb(
                        color[0] as f32 / 255.,
                        color[1] as f32 / 255.,
                        color[2] as f32 / 255.,
                    ),
                    base_color_texture: textures.get(&(object.albedo.clone(), true)).cloned(),
                    normal_map_texture: textures.get(&(object.normal.clone(), false)).cloned(),
                    perceptual_roughness: 0.82,
                    cull_mode: None,
                    double_sided: true,
                    alpha_mode: if object.cutout {
                        AlphaMode::Mask(0.46)
                    } else {
                        AlphaMode::Opaque
                    },
                    ..default()
                })
            });
            c.spawn((
                Still,
                Mesh3d(shape.clone()),
                MeshMaterial3d(material.clone()),
                tf,
            ));
            count += 1;
        }
    }
    if let Some(mesh) = land(&src, &text, center, extent) {
        let patches = ground_materials(&src, &text, &mesh, images).unwrap_or_else(|| {
            let tex = field(&text, "ColorMap")
                .and_then(|k| read_image(&src, k, 2048, true).map(|t| images.add(t)));
            vec![(
                mesh,
                StandardMaterial {
                    base_color_texture: tex,
                    perceptual_roughness: 0.95,
                    ..default()
                },
            )]
        });
        info!("Drawing terrain with {} material batches", patches.len());
        for (shape, material) in patches {
            c.spawn((
                Still,
                Mesh3d(meshes.add(shape)),
                MeshMaterial3d(materials.add(material)),
                Transform::default(),
            ));
            count += 1;
        }
    }
    info!("Loaded {count} instances from {}", a.source);
    count > 0
}

// Terrain detail is part of rendering only. Select one of the authored
// materials per cell, with shared normals so light stays continuous. Standard
// materials keep the same geometry available to the ray-query pass.
struct Detail {
    slot: usize,
    color: Image,
    normal: Option<Image>,
    mean: Vec3,
}
fn detail_texture(src: &Source, path: &str, srgb: bool) -> Option<Image> {
    let source = ::image::open(src.get(path)?).ok()?;
    let mut pixels = if source.width().max(source.height()) > 1024 {
        source.thumbnail(1024, 1024)
    } else {
        source
    }
    .into_rgba8();
    let mut image = Image::from_dynamic(
        ::image::DynamicImage::ImageRgba8(pixels.clone()),
        srgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    // Stock color and normal maps repeat over large areas. Without mipmaps
    // the horizon shimmers as the camera moves.
    while pixels.width() > 1 || pixels.height() > 1 {
        pixels = ::image::imageops::thumbnail(
            &pixels,
            (pixels.width() / 2).max(1),
            (pixels.height() / 2).max(1),
        );
        image.data.as_mut()?.extend_from_slice(pixels.as_raw());
        image.texture_descriptor.mip_level_count += 1;
    }
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        anisotropy_clamp: 4,
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    Some(image)
}
fn detail_specs(text: &str) -> Vec<(String, String)> {
    let Some(section) = field(text, "DetailMaps") else {
        return Vec::new();
    };
    let mut reader = Reader::from_str(section);
    let mut specs = Vec::new();
    while let Ok(event) = reader.read_event() {
        match event {
            Event::Start(tag) | Event::Empty(tag) if tag.name().as_ref() == b"DetailMap" => {
                let read = |key: &str| {
                    tag.try_get_attribute(key)
                        .ok()
                        .flatten()
                        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                        .unwrap_or_default()
                };
                specs.push((read("colorpath"), read("normalpath")));
                if specs.len() == 4 {
                    break;
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    specs
}
fn details(src: &Source, text: &str) -> Vec<Detail> {
    use rayon::prelude::*;
    detail_specs(text)
        .into_par_iter()
        .enumerate()
        .filter_map(|(slot, (albedo, normal))| {
            let (color, normal) = rayon::join(
                || detail_texture(src, &albedo, true),
                || detail_texture(src, &normal, false),
            );
            let color = color?;
            // Last mip supplies the representative color used to choose details
            // on maps that do not provide explicit weights.
            let data = color.data.as_ref()?.last_chunk::<4>()?;
            let mean = rgb_linear(data);
            Some(Detail {
                slot,
                color,
                normal,
                mean,
            })
        })
        .collect()
}
fn rgb_linear(c: &[u8]) -> Vec3 {
    let rgb = LinearRgba::from(Color::srgb_u8(c[0], c[1], c[2]));
    Vec3::new(rgb.red, rgb.green, rgb.blue)
}
fn sample(map: &::image::RgbaImage, p: [f32; 3]) -> [u8; 4] {
    let col = |x: f32, w: u32| ((x * (w as f32) / 1024.) as u32).min(w - 1);
    map.get_pixel(
        col(p[0] + 512., map.width()),
        col(511. - p[2], map.height()),
    )
    .0
}
fn detail_for(detail: &[Detail], weights: Option<[u8; 4]>, base: Vec3) -> usize {
    if let Some([r, g, b, _]) = weights {
        let a = 255u16.saturating_sub(r as u16 + g as u16 + b as u16) as u8;
        let w = [r, g, b, a];
        return detail
            .iter()
            .enumerate()
            .max_by_key(|(_, d)| w[d.slot])
            .unwrap()
            .0;
    }
    let distance = |d: &Detail| {
        let chroma = |v: Vec3| v / v.element_sum().max(0.01);
        chroma(base).distance_squared(chroma(d.mean)) + base.distance_squared(d.mean) * 0.12
    };
    detail
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
        .unwrap()
        .0
}
#[derive(Default)]
struct GroundPatch {
    p: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    n: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    idx: Vec<u32>,
    remap: Vec<u32>,
}
fn ground_materials(
    src: &Source,
    text: &str,
    mesh: &Mesh,
    images: &mut Assets<Image>,
) -> Option<Vec<(Mesh, StandardMaterial)>> {
    let map = |name: &str| {
        ::image::open(src.get(field(text, name)?)?)
            .ok()
            .map(|i| i.into_rgba8())
    };
    let base = map("ColorMap")?;
    let weights = map("WeightMap");
    let detail = details(src, text);
    if detail.is_empty() {
        return None;
    }
    let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let normal = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
    let Indices::U32(indices) = mesh.indices()? else {
        return None;
    };
    let base: Vec<_> = positions
        .iter()
        .map(|&p| rgb_linear(&sample(&base, p)))
        .collect();
    let mut patches: Vec<_> = detail
        .iter()
        .map(|_| GroundPatch {
            remap: vec![u32::MAX; positions.len()],
            ..default()
        })
        .collect();
    for corners in indices.as_chunks::<6>().0 {
        let i = corners[0] as usize;
        let layer = detail_for(
            &detail,
            weights.as_ref().map(|m| sample(m, positions[i])),
            base[i],
        );
        let patch = &mut patches[layer];
        for &source in corners {
            let j = source as usize;
            let index = &mut patch.remap[j];
            if *index == u32::MAX {
                *index = patch.p.len() as u32;
                let p = positions[j];
                patch.p.push(p);
                patch.n.push(normal[j]);
                patch.uv.push([p[0] * 0.1, -p[2] * 0.1]);
                // Match the broad albedo while preserving variation within each tile.
                let tint = (base[j] / detail[layer].mean.max(Vec3::splat(0.025)))
                    .clamp(Vec3::splat(0.08), Vec3::splat(5.));
                patch.colors.push(tint.extend(1.).to_array());
            }
            patch.idx.push(*index);
        }
    }
    let mut result = Vec::new();
    for (patch, layer) in patches.into_iter().zip(detail) {
        if patch.idx.is_empty() {
            continue;
        }
        let mut mesh = height_surface(patch.p, patch.uv, patch.idx, patch.n);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, patch.colors);
        result.push((
            mesh,
            StandardMaterial {
                base_color_texture: Some(images.add(layer.color)),
                normal_map_texture: layer.normal.map(|n| images.add(n)),
                perceptual_roughness: 0.93,
                ..default()
            },
        ));
    }
    Some(result)
}

// Several arenas cover the heightfield with an entire courtyard built from
// one environment object. Its broad walkable faces need world-scale detail,
// while the vertical faces and trim retain their authored UV layout.
fn floor_detail(
    src: &Source,
    object: &mut Raw,
    scale: Vec3,
) -> Option<(Mesh, StandardMaterial, Image, Option<Image>)> {
    use bevy::mesh::VertexAttributeValues;
    let mesh = &object.mesh;
    let pos = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let n = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
    let VertexAttributeValues::Float32x2(uv) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)? else {
        return None;
    };
    let Indices::U32(idx) = mesh.indices()? else {
        return None;
    };
    let mut area = 0.;
    let mut best = 0.;
    let mut sample_uv = Vec2::ZERO;
    let mut top = Vec::new();
    let mut rest = Vec::new();
    for tri in idx.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| Vec3::from_array(pos[i as usize]) * scale);
        let cross = (b - a).cross(c - a);
        if cross.y > 0.9 * cross.length() {
            area += cross.y * 0.5;
            if cross.y > best {
                best = cross.y;
                sample_uv = tri
                    .iter()
                    .map(|&i| Vec2::from_array(uv[i as usize]))
                    .sum::<Vec2>()
                    / 3.;
            }
            top.extend(tri);
        } else {
            rest.extend(tri);
        }
    }
    if area < 128. || rest.is_empty() {
        return None;
    }
    let sample = |map: &::image::RgbaImage, coord: Vec2| {
        let pixel = |f: f32, size: u32| ((f.rem_euclid(1.) * size as f32) as u32).min(size - 1);
        map.get_pixel(pixel(coord.x, map.width()), pixel(coord.y, map.height()))
            .0
    };
    let mask = ::image::open(src.get(field(&object.text, "WeightMap")?)?)
        .ok()?
        .into_rgba8();
    let [r, g, b, _] = sample(&mask, sample_uv);
    let weights = [
        r,
        g,
        b,
        255u16.saturating_sub(r as u16 + g as u16 + b as u16) as u8,
    ];
    let dominant = (0..4).max_by_key(|&i| weights[i])?;
    let (color, normal) = detail_specs(&object.text).into_iter().nth(dominant)?;
    let (color, normal) = rayon::join(
        || detail_texture(src, &color, true),
        || detail_texture(src, &normal, false),
    );
    let color = color?;
    let mean = rgb_linear(color.data.as_ref()?.last_chunk::<4>()?).max(Vec3::splat(0.025));
    let albedo = ::image::open(src.get(&object.albedo)?).ok()?.into_rgba8();
    let tint: Vec<[f32; 4]> = uv
        .iter()
        .map(|&coord| {
            let color = rgb_linear(&sample(&albedo, Vec2::from_array(coord)));
            (color / mean)
                .clamp(Vec3::splat(0.13), Vec3::splat(4.))
                .extend(1.)
                .to_array()
        })
        .collect();
    let tiled = pos
        .iter()
        .map(|p| [p[0] * scale.x / 5., -p[2] * scale.z / 5.])
        .collect();
    let mut floor = surface(pos.to_vec(), tiled, top, n.to_vec());
    floor.insert_attribute(Mesh::ATTRIBUTE_COLOR, tint);
    object.mesh.insert_indices(Indices::U32(rest));
    Some((
        floor,
        StandardMaterial {
            perceptual_roughness: 0.92,
            ..default()
        },
        color,
        normal,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atmosphere_comes_from_level_not_actor_parameters() {
        let a = weather(
            r#"<LevelScriptParameters><parameter name="Sky Tint" val="255, 192, 146"/><parameter name="Sky Rotation" val="50"/></LevelScriptParameters><Sky><RayToSun r0="1" r1="0.2" r2="0"/></Sky><ActorObjects><parameter name="Sky Rotation" val="0"/></ActorObjects>"#,
        );
        assert!(a.tint.x > a.tint.y && a.tint.y > a.tint.z);
        assert!(a.direction.x > 0.9);
        assert!((a.rotation - 50f32.to_radians()).abs() < 0.001);
    }
    #[test]
    fn terrain_layer_selection_respects_authored_channel_numbers() {
        let layers: Vec<_> = (0..4)
            .map(|slot| Detail {
                slot,
                color: Image::default(),
                normal: None,
                mean: Vec3::new(0.2, 0.1 * (slot + 1) as f32, 0.3),
            })
            .collect();
        for (expected, sample) in [
            [255, 0, 0, 0],
            [0, 200, 20, 255],
            [0, 10, 255, 255],
            [12, 36, 2, 255],
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(detail_for(&layers, Some(sample), Vec3::ZERO), expected);
        }
        assert_eq!(detail_for(&layers, None, layers[2].mean), 2);
        assert_eq!(
            detail_for(&layers[1..], Some([0, 10, 200, 255]), Vec3::ZERO),
            1
        );
    }
}

// Deterministic surface heights for interaction come from Arena::water.
// Only the normal-map phase depends on presentation, including replay scrubs.
#[derive(Component)]
pub(super) struct Current;
pub(super) fn tide(
    client: Res<super::Client>,
    surfaces: Query<&MeshMaterial3d<StandardMaterial>, With<Current>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let phase = (client.state().tick % 24000) as f32 / 24000.;
    for h in &surfaces {
        if let Some(mut m) = materials.get_mut(&h.0) {
            m.uv_transform =
                bevy::math::Affine2::from_translation(Vec2::new(phase * 4., phase * 9.))
        }
    }
}
fn water(
    c: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    a: &Arena,
    src: &Source,
) {
    if a.water.is_empty() {
        return;
    }
    let normal = read_image(
        src,
        "Data/Textures/Terrain/DetailTextures/sea_waves_n.tga",
        1024,
        false,
    )
    .map(|image| images.add(image));
    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.73, 0.89, 0.92, 0.84),
        base_color_texture: read_image(
            src,
            "Data/Textures/Terrain/DetailTextures/sea_waves_c.tga",
            1024,
            true,
        )
        .map(|mut image| {
            // Retail wave alpha encodes specular response. Using it as
            // opacity makes the entire surface almost invisible.
            if let Some(rgba) = &mut image.data {
                for pixel in rgba.as_chunks_mut::<4>().0 {
                    pixel[3] = 255;
                }
            }
            images.add(image)
        }),
        normal_map_texture: normal,
        metallic: 0.13,
        perceptual_roughness: 0.26,
        reflectance: 0.65,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    for volume in a.water.iter().filter(|v| !v.invisible) {
        let [x, y, z] = volume.axes.map(|axis| world(axis) * 2.);
        let center = world(volume.center) + y;
        let n = 96usize;
        let mut pos = Vec::new();
        let mut uv = vec![];
        let mut triangles = vec![];
        for j in 0..=n {
            for i in 0..=n {
                let u = 2. * i as f32 / n as f32 - 1.;
                let v = 2. * j as f32 / n as f32 - 1.;
                let p = center + x * u + z * v;
                pos.push(p.to_array());
                uv.push([u * x.length() / 6., v * z.length() / 6.]);
                if i < n && j < n {
                    let k = (j * (n + 1) + i) as u32;
                    let next = k + n as u32 + 1;
                    triangles.extend([k, next, k + 1, k + 1, next, next + 1]);
                }
            }
        }
        c.spawn((
            Still,
            Current,
            NotShadowCaster,
            Mesh3d(meshes.add(surface(pos, uv, triangles, vec![]))),
            MeshMaterial3d(material.clone()),
            Transform::default(),
        ));
    }
}
