//! Convert the installed object-space normals to tangent space in the bind
//! pose once, so Bevy can shade the skinned character with its usual PBR path.
use super::*;
use ::image::{Rgba, RgbaImage};
use bevy::{light::NotShadowCaster, mesh::VertexAttributeValues};

pub(super) const NORMALS: [&str; 5] = [
    "rats/rat/rat_n",
    "IGF_Turner/IGF_Turner_normal",
    "cats/cat_body_n",
    "dogs/dog_soldier_n",
    "IGF_Wolf/IGF_Wolf_Normal",
];
pub(super) const FINS: [&str; 5] = [
    "rats/rat/rat_fur_1",
    "IGF_Turner/IGF_Turner_fur",
    "",
    "",
    "IGF_Wolf/male_wolf_fur_1",
];

pub(super) fn image(raw: RgbaImage, srgb: bool) -> Image {
    Image::from_dynamic(
        ::image::DynamicImage::ImageRgba8(raw),
        srgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn sample(raw: &RgbaImage, uv: Vec2) -> [u8; 4] {
    let coord = |value: f32, max: u32| ((value * max as f32) as u32).min(max - 1);
    raw.get_pixel(coord(uv.x, raw.width()), coord(uv.y, raw.height()))
        .0
}

pub(super) fn tangents(mesh: &mut Mesh, verts: &mut [Vertex]) {
    let positions = verts.iter().map(|v| v.p.to_array()).collect::<Vec<_>>();
    let normals = verts.iter().map(|v| v.n.to_array()).collect::<Vec<_>>();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    if mesh.generate_tangents().is_ok()
        && let Some(VertexAttributeValues::Float32x4(data)) =
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
    {
        for (v, t) in verts.iter_mut().zip(data) {
            let t = Vec4::from_array(*t);
            if t.is_finite() && t.truncate().length_squared() > 0.5 {
                v.t = t
            }
        }
    }
}

pub(super) fn maps(
    path: &Path,
    normal: &str,
    albedo: &RgbaImage,
    mesh: &Mesh,
    verts: &[Vertex],
) -> Option<(Image, Image)> {
    let normal = ::image::open(path.join(format!("Textures/Characters/{normal}.tga")))
        .ok()?
        .into_rgba8();
    let VertexAttributeValues::Float32x2(uv) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)? else {
        return None;
    };
    let Indices::U32(indices) = mesh.indices()? else {
        return None;
    };
    let side = normal.width().min(1024);
    let edge = side as f32;
    let mut packed = RgbaImage::from_pixel(side, side, Rgba([128, 128, 255, 255]));
    let mut surface = RgbaImage::from_pixel(side, side, Rgba([255, 255, 0, 255]));
    let gloss: [u8; 256] = std::array::from_fn(|i| {
        let spec = (i as f32 / 255.).powf(2.2);
        ((1. - spec).powi(20).max(0.24) * 255.).round() as u8
    });
    for &[i, j, k] in indices.as_chunks::<3>().0 {
        let ids = [i as usize, j as usize, k as usize];
        let [a, b, c] = ids.map(|i| Vec2::from_array(uv[i]) * edge);
        let ab = b - a;
        let ac = c - a;
        let area = ab.perp_dot(ac);
        if area.abs() < 0.0001 {
            continue;
        }
        let lo = a.min(b).min(c).max(Vec2::ZERO).floor().as_uvec2();
        let hi = a.max(b).max(c).min(Vec2::splat(edge)).ceil().as_uvec2();
        let [v0, v1, v2] = ids.map(|i| &verts[i]);
        for y in lo.y..hi.y {
            for x in lo.x..hi.x {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let w1 = (p - a).perp_dot(ac) / area;
                let w2 = ab.perp_dot(p - a) / area;
                let w0 = 1. - w1 - w2;
                if w0 < 0. || w1 < 0. || w2 < 0. {
                    continue;
                }
                let n = (v0.n * w0 + v1.n * w1 + v2.n * w2).normalize_or_zero();
                let t = v0.t * w0 + v1.t * w1 + v2.t * w2;
                let axis = (t.truncate() - n * t.truncate().dot(n)).normalize_or_zero();
                let bitangent = n.cross(axis) * t.w.signum();
                let pos = p / edge;
                let [r, g, b, _] = sample(&normal, pos);
                // The source convention stores X, -Z, Y in RGB.
                let obj =
                    vec3(r as f32 - 127.5, b as f32 - 127.5, 127.5 - g as f32).normalize_or_zero();
                let local = vec3(axis.dot(obj), bitangent.dot(obj), n.dot(obj).max(0.08))
                    .normalize_or_zero();
                let [r, g, b] = local.to_array().map(|f| ((f + 1.) * 127.5).round() as u8);
                packed.put_pixel(x, y, Rgba([r, g, b, 255]));
                surface.put_pixel(
                    x,
                    y,
                    Rgba([255, gloss[sample(albedo, pos)[3] as usize], 0, 255]),
                );
            }
        }
    }
    Some((image(packed, false), image(surface, false)))
}

pub(super) struct Fur {
    vertices: Vec<Vertex>,
    mesh: Mesh,
    pub(super) material: Handle<StandardMaterial>,
}
pub(super) struct Layer {
    pub entity: Entity,
    pub mesh: Handle<Mesh>,
}

impl Fur {
    /// Stock fin OBJs contain the entire character plus either quads
    /// or split quads rooted in the body. Strip matching body triangles
    /// and inherit the attachment's weights and coat color at each tip.
    pub fn load(
        path: &Path,
        fins: &str,
        center: Vec3,
        body: &[Vertex],
        albedo: &RgbaImage,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Option<Self> {
        let key = |p: Vec3| (p * 1_000_000.).round().as_ivec3().to_array();
        let roots = body
            .iter()
            .enumerate()
            .map(|(i, v)| (key(v.p), i))
            .collect::<BTreeMap<_, _>>();
        let source = fs::read_to_string(path.join(format!("Models/Characters/{fins}.obj"))).ok()?;
        let mut points = Vec::new();
        let mut faces = Vec::new();
        let mut attached = Vec::new();
        for line in source.lines() {
            let mut tokens = line.split_ascii_whitespace();
            match tokens.next() {
                Some("v") => {
                    let mut coord = || tokens.next()?.parse::<f32>().ok().filter(|x| x.is_finite());
                    let p = vec3(coord()?, coord()?, coord()?) - center;
                    attached.push(roots.get(&key(p)).copied());
                    points.push(p);
                }
                Some("f") => {
                    let mut corner = || {
                        tokens
                            .next()?
                            .split('/')
                            .next()?
                            .parse::<usize>()
                            .ok()?
                            .checked_sub(1)
                            .filter(|&i| i < points.len())
                    };
                    let (a, b, c) = (corner()?, corner()?, corner()?);
                    faces.push([a, b, c]);
                    if let Some(d) = corner() {
                        faces.push([a, c, d]);
                    }
                }
                _ => {}
            }
        }
        let mut verts = vec![];
        let mut colors = vec![];
        let mut texcoords = vec![];
        let mut ownership = attached.clone();
        for tri in &faces {
            if tri.iter().all(|&i| attached[i].is_some()) {
                continue;
            }
            for &i in tri.iter().filter(|&&i| attached[i].is_none()) {
                for &j in tri {
                    if let Some(root) = attached[j]
                        && ownership[i].is_none_or(|old| {
                            points[i].distance_squared(body[root].p)
                                < points[i].distance_squared(body[old].p)
                        })
                    {
                        ownership[i] = Some(root);
                    }
                }
            }
        }
        for tri in &faces {
            if tri.iter().all(|&i| attached[i].is_some())
                || tri.iter().any(|&i| ownership[i].is_none())
            {
                continue;
            }
            let a = tri.iter().filter_map(|&i| ownership[i]).min()?;
            for &i in tri {
                let base = ownership[i]?;
                let mut v = body[base].clone();
                v.p = points[i];
                let [r, g, b, _] = sample(albedo, Vec2::from_array(v.uv));
                let color = Color::srgb_u8(r, g, b).to_linear();
                colors.push([color.red, color.green, color.blue, 1.]);
                texcoords.push([
                    if base == a { 0. } else { 1. },
                    if attached[i].is_some() { 1. } else { 0. },
                ]);
                verts.push(v);
            }
        }
        if verts.is_empty() {
            return None;
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, texcoords);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        let texture = ::image::open(path.join("Textures/fur_fin.tga"))
            .ok()?
            .into_rgba8();
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image(texture, true))),
            alpha_mode: AlphaMode::Mask(0.36),
            perceptual_roughness: 0.96,
            cull_mode: None,
            double_sided: true,
            ..default()
        });
        Some(Self {
            vertices: verts,
            mesh,
            material,
        })
    }
    // A fin has its own alpha texture, so its vertex colors must sample
    // the painted body at each root before the albedo is sent to the GPU.
    // Keep those colors alongside the material to avoid per-frame work.
    pub fn paint(&self, image: &Image) -> Option<Vec<[f32; 4]>> {
        let pixels = image.data.as_deref()?.as_chunks::<4>().0;
        let at = |v: f32, size: u32| ((v * size as f32) as u32).min(size - 1) as usize;
        self.vertices
            .iter()
            .map(|v| {
                let x = at(v.uv[0], image.width());
                let y = at(v.uv[1], image.height());
                let &[r, g, b, _] = pixels.get(y * image.width() as usize + x)?;
                let c = Color::srgb_u8(r, g, b).to_linear();
                Some([c.red, c.green, c.blue, 1.])
            })
            .collect()
    }
    pub fn tint(&self, color: [f32; 3]) -> Option<Vec<[f32; 4]>> {
        let VertexAttributeValues::Float32x4(base) = self.mesh.attribute(Mesh::ATTRIBUTE_COLOR)?
        else {
            return None;
        };
        Some(
            base.iter()
                .map(|c| [c[0] * color[0], c[1] * color[1], c[2] * color[2], c[3]])
                .collect(),
        )
    }
    pub fn spawn(
        &self,
        cmd: &mut Commands,
        meshes: &mut Assets<Mesh>,
        colors: Option<&[[f32; 4]]>,
    ) -> Layer {
        let mut mesh = self.mesh.clone();
        if let Some(colors) = colors {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors.to_vec());
        }
        let mesh = meshes.add(mesh);
        let entity = cmd
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(self.material.clone()),
                NotShadowCaster,
                Transform::default(),
            ))
            .id();
        Layer { mesh, entity }
    }
    pub fn skin(&self, mesh: &mut Mesh, pose: &[Mat4], offsets: &[Vec3]) {
        update_mesh(&self.vertices, mesh, pose, offsets);
    }
}

// Sparse displacements stay in OBJ vertex order, before seam expansion.
// Four in-between shapes close the fingers without crossing through the palm.
#[derive(Default)]
pub(super) struct Morphs {
    count: usize,
    shape: Vec<Vec3>,
    keys: [Vec<(usize, Vec3)>; 11],
}
pub(super) type Expression = [u8; 5];
impl Morphs {
    pub fn load(path: &Path, obj: &str, base: &[Vec3], shape: Option<&str>) -> Self {
        let mut result = Self {
            count: base.len(),
            ..default()
        };
        if let Some(name) = shape
            && let Ok(raw) = fs::read_to_string(path.join(format!("Models/Characters/{name}.obj")))
        {
            let deltas = raw
                .lines()
                .filter_map(|s| s.strip_prefix("v "))
                .zip(base)
                .map(|(s, p)| {
                    let mut words = s.split_ascii_whitespace();
                    let mut coord = || words.next()?.parse::<f32>().ok().filter(|x| x.is_finite());
                    let d = vec3(coord()?, coord()?, coord()?) - *p;
                    (d.length() < 0.5).then_some(d)
                })
                .collect::<Option<Vec<_>>>();
            if let Some(deltas) = deltas.filter(|x| x.len() == base.len()) {
                result.shape = deltas;
            }
        }
        let names = [
            "fist_l0",
            "fist_l1",
            "fist_l2",
            "fist_l3",
            "fist_r0",
            "fist_r1",
            "fist_r2",
            "fist_r3",
            "wink_l",
            "wink_r",
            "mouth_open",
        ];
        for (name, key) in names.into_iter().zip(&mut result.keys) {
            let file = path.join(format!("Models/Characters/{obj}_{name}.obj"));
            let Ok(raw) = fs::read_to_string(file) else {
                continue;
            };
            let mut count = 0;
            // Some files append another OBJ group. The first group
            // corresponds to the render mesh.
            for (index, line) in raw
                .lines()
                .filter_map(|s| s.strip_prefix("v "))
                .take(base.len())
                .enumerate()
            {
                let mut words = line.split_ascii_whitespace();
                let mut coord = || words.next()?.parse::<f32>().ok().filter(|x| x.is_finite());
                let (Some(x), Some(y), Some(z)) = (coord(), coord(), coord()) else {
                    break;
                };
                let delta = vec3(x, y, z) - base[index];
                if delta.length_squared() > 0.25 {
                    break;
                }
                if delta.length_squared() > 0.00000001 {
                    key.push((index, delta))
                }
                count += 1;
            }
            // Reject meshes with a different topology or basis.
            if count != base.len() || key.len() > base.len() / 2 {
                key.clear();
            }
        }
        result
    }
    pub fn apply(&self, expression: Expression) -> Vec<Vec3> {
        if expression == [0; 5] {
            return self.shape.clone();
        }
        let mut out = if self.shape.is_empty() {
            vec![Vec3::ZERO; self.count]
        } else {
            self.shape.clone()
        };
        let mut apply = |slot: usize, weight: f32| {
            for &(i, delta) in &self.keys[slot] {
                out[i] += delta * weight;
            }
        };
        for (index, value) in expression.into_iter().enumerate() {
            if value == 0 {
                continue;
            }
            let amount = f32::from(value) / 255.;
            if index < 2 {
                let frame = amount * 4.;
                let high = frame.floor() as usize;
                let t = frame.fract();
                if high != 0 {
                    apply(index * 4 + high - 1, 1. - t);
                }
                if high != 4 {
                    apply(index * 4 + high, t);
                }
            } else {
                apply(index + 6, amount);
            }
        }
        out
    }
}

pub(super) fn expression(keys: Expression, a: &Actor, phase: f32, speaking: bool) -> Expression {
    let mut result = keys;
    if !a.alive() || a.stunned > rag::STAND {
        return [0, 0, 255, 255, 36];
    }
    if a.gear != Gear::Empty {
        result[1] = result[1].max(211);
    }
    if a.reserve[0] != Gear::Empty || matches!(a.gear, Gear::Staff | Gear::Spear) {
        result[0] = result[0].max(211);
    }
    let blink = (1. - ((phase % 4.32) - 3.51).abs() / 0.09).clamp(0., 1.);
    for eye in &mut result[2..4] {
        *eye = (*eye).max((blink * 255.) as u8);
    }
    if speaking {
        let syllable = (phase * 28.).sin().abs();
        result[4] = result[4].max((syllable * 155.) as u8);
    }
    result
}
