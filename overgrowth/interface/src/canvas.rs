// SPDX-License-Identifier: Apache-2.0
//! Render egui through the active game device. Keep whole glyph atlases
//! alive across frames and upload only modified rectangles as text changes.
use super::*;
use egui::{
    Align2, Context, FontData, FontDefinitions, FontFamily, FontId, Id, LayerId, Mesh, Order,
    Painter, Shape, Stroke, StrokeKind, TextureId,
    epaint::{self, CubicBezierShape, ImageData, Primitive, RectShape},
};
use std::collections::HashMap;

pub type Layer = u32;
pub const BACK: Layer = u32::MAX;
pub const FRONT: Layer = u32::MAX - 1;
pub const TIP: Layer = u32::MAX - 2;
fn layer(id: Layer) -> LayerId {
    LayerId::new(
        match id {
            BACK => Order::Background,
            FRONT => Order::Foreground,
            TIP => Order::Tooltip,
            _ => Order::Middle,
        },
        Id::unique(id),
    )
}
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::NoUninit)]
pub struct Vertex {
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub color: [u8; 4],
}
const _: () = assert!(size_of::<Vertex>() == 20);
#[derive(Clone, Copy)]
pub struct Draw {
    /// None is the glyph and white-pixel atlas. User textures are stable
    /// engine identifiers instead of driver handles.
    pub texture: Option<u64>,
    pub clip: Rect,
    pub first: usize,
    pub count: usize,
}
#[derive(Default)]
pub struct Batch {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
    pub commands: Vec<Draw>,
}
pub struct TextureUpdate {
    pub origin: Option<[usize; 2]>,
    pub size: [usize; 2],
    pub rgba: Vec<[u8; 4]>,
}
#[derive(Default)]
pub struct Frame {
    pub batches: Vec<Batch>,
    pub uploads: Vec<TextureUpdate>,
    pub clipboard: Option<String>,
}
impl Frame {
    fn append(&mut self, clip: Rect, mesh: epaint::Mesh16) {
        if mesh.vertices.is_empty() || mesh.indices.is_empty() || !clip.is_positive() {
            return;
        }
        let texture = match mesh.texture_id {
            TextureId::User(t) => Some(t),
            TextureId::Managed(_) => None,
        };
        if self
            .batches
            .last()
            .is_none_or(|b| b.vertices.len() + mesh.vertices.len() > 65535)
        {
            self.batches.push(Batch::default());
        }
        let batch = self.batches.last_mut().unwrap();
        let base = batch.vertices.len() as u16;
        let first = batch.indices.len();
        let count = mesh.indices.len();
        batch
            .vertices
            .extend(mesh.vertices.into_iter().map(|v| Vertex {
                position: v.pos.into(),
                uv: v.uv.into(),
                color: straight(v.color),
            }));
        batch
            .indices
            .extend(mesh.indices.into_iter().map(|i| i + base));
        batch.commands.push(Draw {
            texture,
            clip,
            first,
            count,
        });
    }
}
fn straight(c: Color32) -> [u8; 4] {
    // Both game backends use straight-alpha blending for this pass.
    if c.a() == 255 {
        return c.to_array();
    }
    if c.a() == 0 {
        return [255, 255, 255, 0];
    }
    c.to_srgba_unmultiplied()
}
#[derive(Default)]
struct Path {
    points: Vec<Pos2>,
    clips: Vec<Rect>,
}
pub struct Canvas {
    pub ctx: Context,
    definitions: FontDefinitions,
    fonts: Vec<FontId>,
    pub frame: Frame,
    paths: HashMap<Layer, Path>,
    screen: Rect,
    in_pass: bool,
}
impl Default for Canvas {
    fn default() -> Self {
        let ctx = Context::default();
        ctx.options_mut(|o| {
            o.zoom_with_keyboard = false;
        });
        Self {
            ctx,
            definitions: FontDefinitions::default(),
            fonts: vec![FontId::monospace(13.)],
            frame: Frame::default(),
            paths: HashMap::default(),
            screen: Rect::EVERYTHING,
            in_pass: false,
        }
    }
}
impl Canvas {
    pub fn font(&self, handle: usize, size: f32) -> FontId {
        let mut font = self
            .fonts
            .get(handle.wrapping_sub(1))
            .unwrap_or(&self.fonts[0])
            .clone();
        if size.is_finite() && size > 0. {
            font.size = size.clamp(1., 512.)
        }
        font
    }
    pub fn register(&mut self, data: Vec<u8>, size: f32) -> usize {
        let family_name = format!("game-face-{}", self.fonts.len());
        let family = FontFamily::Name(family_name.clone().into());
        let fallback = self
            .definitions
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        let mut fonts = vec![family_name.clone()];
        fonts.extend(fallback);
        self.definitions
            .font_data
            .insert(family_name, FontData::from_owned(data).into());
        self.definitions.families.insert(family.clone(), fonts);
        self.ctx.set_fonts(self.definitions.clone());
        self.fonts.push(FontId::new(size, family));
        self.fonts.len()
    }
    pub fn begin(&mut self, screen: Rect, mut input: egui::RawInput) {
        if self.in_pass {
            self.finish(&[]);
        }
        self.in_pass = true;
        self.screen = screen;
        input.screen_rect = Some(screen);
        self.ctx.begin_pass(input);
        self.paths.clear();
    }
    pub fn finish(&mut self, order: &[Layer]) {
        if !std::mem::take(&mut self.in_pass) {
            return;
        }
        // Script windows can be opened and closed across separate AS calls.
        // Respect the host's window stack even for overlapping child panels.
        let mut layers = vec![layer(BACK)];
        layers.extend(order.iter().copied().map(layer));
        layers.extend([layer(FRONT), layer(TIP)]);
        let mut shapes = self
            .ctx
            .graphics_mut(|g| g.drain(&layers, &Default::default()));
        let mut output = self.ctx.end_pass();
        shapes.append(&mut output.shapes);
        for command in output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                self.frame.clipboard = Some(text)
            }
        }
        for (id, updates) in output.textures_delta.set.drain() {
            if id != TextureId::default() {
                continue;
            }
            for delta in updates {
                let ImageData::Color(image) = delta.image;
                if delta.pos.is_none() {
                    self.frame.uploads.clear()
                }
                self.frame.uploads.push(TextureUpdate {
                    origin: delta.pos,
                    size: image.resolution(),
                    rgba: image.pixels().iter().copied().map(straight).collect(),
                });
            }
        }
        output.textures_delta.clear();
        self.frame.batches.clear();
        for item in self.ctx.tessellate(shapes, output.pixels_per_point) {
            if let Primitive::Mesh(mesh) = item.primitive {
                let clip = item.clip_rect.intersect(self.screen);
                for piece in mesh.split_to_u16() {
                    self.frame.append(clip, piece)
                }
            }
        }
    }
    pub fn painter(&self, id: Layer) -> Painter {
        let clip = self
            .paths
            .get(&id)
            .and_then(|p| p.clips.last())
            .copied()
            .unwrap_or(self.screen);
        Painter::new(self.ctx.clone(), layer(id), clip)
    }
    pub fn clip(&mut self, id: Layer, area: Rect, intersect: bool) {
        let path = self.paths.entry(id).or_default();
        let region = if intersect {
            path.clips.last().copied().unwrap_or(self.screen)
        } else {
            self.screen
        };
        path.clips.push(area.intersect(region));
    }
    pub fn pop_clip(&mut self, id: Layer) {
        if let Some(path) = self.paths.get_mut(&id) {
            path.clips.pop();
        }
    }
    pub fn text_size(&self, text: &str, font: FontId, wrap: f32) -> Vec2 {
        if !self.in_pass {
            return vec2(text.chars().count() as f32 * font.size * 0.55, font.size);
        }
        let g = self.painter(BACK).layout(
            text.to_owned(),
            font.clone(),
            Color32::WHITE,
            if wrap > 0. { wrap } else { f32::INFINITY },
        );
        let h = g.rows.len().max(1) as f32 * font.size;
        vec2(g.size().x.ceil(), h.max(g.size().y))
    }
    pub fn text(
        &self,
        id: Layer,
        pos: Pos2,
        font: FontId,
        col: Color32,
        text: &str,
        wrap: f32,
        clip: Option<Rect>,
    ) {
        if text.is_empty() || col.a() == 0 || !self.in_pass {
            return;
        }
        let mut paint = self.painter(id);
        if let Some(clip) = clip {
            paint.shrink_clip_rect(clip)
        }
        if wrap > 0. {
            let galley = paint.layout(text.into(), font, col, wrap);
            paint.galley(pos, galley, col);
        } else {
            paint.text(pos, Align2::LEFT_TOP, text, font, col);
        }
    }
    pub fn line(&self, id: Layer, points: Vec<Pos2>, closed: bool, col: u32, weight: f32) {
        if points.len() < 2 {
            return;
        }
        let stroke = Stroke::new(weight, color(col));
        self.painter(id).add(if closed {
            Shape::closed_line(points, stroke)
        } else {
            Shape::line(points, stroke)
        });
    }
    pub fn fill(&self, id: Layer, points: Vec<Pos2>, col: u32) {
        if points.len() >= 3 {
            self.painter(id)
                .add(Shape::convex_polygon(points, color(col), Stroke::NONE));
        }
    }
    pub fn rect(
        &self,
        id: Layer,
        rect: Rect,
        col: u32,
        rounding: f32,
        corners: i32,
        stroke: Option<f32>,
    ) {
        let radius = rounding.round() as u8;
        let r = |bit| {
            if corners & 0x1f0 == 0 || corners & bit != 0 {
                radius
            } else {
                0
            }
        };
        let style = egui::CornerRadius {
            nw: r(16),
            ne: r(32),
            sw: r(64),
            se: r(128),
        };
        if let Some(thickness) = stroke {
            self.painter(id).rect_stroke(
                rect,
                style,
                Stroke::new(thickness, color(col)),
                StrokeKind::Inside,
            );
        } else {
            self.painter(id).rect_filled(rect, style, color(col));
        }
    }
    pub fn image(&self, id: Layer, tex: u64, bounds: Rect, uv: Rect, col: u32, radius: f32) {
        if radius <= 0. {
            // Image corners are exact texel boundaries. Tessellating a filled
            // rect adds a feathered border and leaks adjacent atlas cells.
            let corners = |r: Rect| {
                [
                    r.left_top(),
                    r.right_top(),
                    r.right_bottom(),
                    r.left_bottom(),
                ]
            };
            self.quad(id, tex, corners(bounds), corners(uv), col);
        } else {
            self.painter(id).add(
                RectShape::filled(bounds, radius, color(col))
                    .with_texture(TextureId::User(tex), uv),
            );
        }
    }
    pub fn gradient(&self, id: Layer, bounds: Rect, colors: [u32; 4]) {
        let mut m = Mesh::default();
        for (pos, c) in [
            bounds.left_top(),
            bounds.right_top(),
            bounds.right_bottom(),
            bounds.left_bottom(),
        ]
        .into_iter()
        .zip(colors)
        {
            m.colored_vertex(pos, color(c));
        }
        m.indices.extend([0, 1, 2, 0, 2, 3]);
        self.painter(id).add(Shape::mesh(m));
    }
    pub fn quad(&self, id: Layer, tex: u64, corners: [Pos2; 4], uv: [Pos2; 4], col: u32) {
        let mut m = Mesh::with_texture(TextureId::User(tex));
        m.vertices
            .extend(corners.into_iter().zip(uv).map(|(pos, uv)| epaint::Vertex {
                pos,
                uv,
                color: color(col),
            }));
        m.indices.extend([0, 1, 2, 0, 2, 3]);
        self.painter(id).add(Shape::mesh(m));
    }
    pub fn circle(
        &self,
        id: Layer,
        c: Pos2,
        r: f32,
        col: u32,
        thickness: Option<f32>,
        segments: i32,
    ) {
        if r <= 0. {
            return;
        }
        if segments > 2 {
            let n = segments.min(4096);
            let points = (0..n)
                .map(|i| c + Vec2::angled(std::f32::consts::TAU * i as f32 / n as f32) * r)
                .collect();
            if let Some(t) = thickness {
                self.line(id, points, true, col, t)
            } else {
                self.fill(id, points, col)
            }
        } else if let Some(t) = thickness {
            self.painter(id)
                .circle_stroke(c, r, Stroke::new(t, color(col)));
        } else {
            self.painter(id).circle_filled(c, r, color(col));
        }
    }
    pub fn bezier(&self, id: Layer, points: [Pos2; 4], col: u32, weight: f32, n: i32) {
        let curve = CubicBezierShape::from_points_stroke(
            points,
            false,
            Color32::TRANSPARENT,
            Stroke::new(weight, color(col)),
        );
        if n <= 0 {
            self.painter(id).add(curve);
        } else {
            let n = n.min(4096);
            self.line(
                id,
                (0..=n).map(|i| curve.sample(i as f32 / n as f32)).collect(),
                false,
                col,
                weight,
            )
        }
    }
    pub fn path(&mut self, id: Layer) -> &mut Vec<Pos2> {
        &mut self.paths.entry(id).or_default().points
    }
    pub fn path_merge(&mut self, id: Layer, p: Pos2) {
        let path = self.path(id);
        if path.last() != Some(&p) {
            path.push(p);
        }
    }
    pub fn path_fill(&mut self, id: Layer, color: u32) {
        let path = std::mem::take(self.path(id));
        self.fill(id, path, color);
    }
    pub fn path_stroke(&mut self, id: Layer, color: u32, closed: bool, width: f32) {
        let path = std::mem::take(self.path(id));
        self.line(id, path, closed, color, width);
    }
    pub fn arc(&mut self, id: Layer, center: Pos2, r: f32, from: f32, to: f32, n: i32) {
        let n = if n > 0 {
            n.min(4096)
        } else {
            ((to - from).abs() * (r.max(1.) * 0.7).sqrt())
                .ceil()
                .clamp(1., 1024.) as i32
        };
        let path = self.path(id);
        path.extend(
            (0..=n).map(|i| center + Vec2::angled(from + (to - from) * i as f32 / n as f32) * r),
        );
    }
    pub fn path_curve(&mut self, id: Layer, end: [Pos2; 3], n: i32) {
        let path = self.path(id);
        let Some(&first) = path.last() else { return };
        let curve = CubicBezierShape::from_points_stroke(
            [first, end[0], end[1], end[2]],
            false,
            Color32::TRANSPARENT,
            Stroke::NONE,
        );
        if n > 0 {
            let n = n.min(4096);
            path.extend((1..=n).map(|i| curve.sample(i as f32 / n as f32)))
        } else {
            path.extend(curve.flatten(None).into_iter().skip(1))
        }
    }
    pub fn path_rect(&mut self, id: Layer, bounds: Rect, r: f32, flags: i32) {
        let r = r.min(bounds.height() * 0.5).min(bounds.width() * 0.5);
        for (i, (p, x, y, bit)) in [
            (bounds.left_top(), 1., 1., 16),
            (bounds.right_top(), -1., 1., 32),
            (bounds.right_bottom(), -1., -1., 128),
            (bounds.left_bottom(), 1., -1., 64),
        ]
        .into_iter()
        .enumerate()
        {
            if r <= 0. || flags & 0x1f0 != 0 && flags & bit == 0 {
                self.path(id).push(p)
            } else {
                let a = std::f32::consts::FRAC_PI_2 * (i as f32 + 2.);
                self.arc(
                    id,
                    p + vec2(x, y) * r,
                    r,
                    a,
                    a + std::f32::consts::FRAC_PI_2,
                    0,
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_mesh_and_incremental_glyph_uploads() {
        let mut g = Canvas::default();
        for i in 0..3 {
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(300., 200.));
            g.begin(screen, Default::default());
            g.clip(70, screen.shrink(1.), false);
            g.rect(70, screen, 0x80804024, 4., 0, None);
            g.text(
                70,
                pos2(20., 20.),
                g.font(1, 20.),
                Color32::WHITE,
                if i == 2 { "New glyphs" } else { "Hello" },
                0.,
                None,
            );
            g.image(
                70,
                25,
                screen.shrink(50.),
                Rect::from_min_size(Pos2::ZERO, vec2(1., 1.)),
                u32::MAX,
                0.,
            );
            g.finish(&[70]);
            assert_eq!(g.frame.batches.len(), 1);
            let b = &g.frame.batches[0];
            assert!(!b.vertices.is_empty());
            assert!(b.indices.iter().all(|&i| (i as usize) < b.vertices.len()));
            assert!(b.commands.iter().any(|cmd| cmd.texture == Some(25)));
            assert!(b.commands.iter().any(|cmd| cmd.texture.is_none()));
            if i == 0 {
                assert!(!g.frame.uploads.is_empty());
            }
            if i == 1 {
                assert!(g.frame.uploads.is_empty());
            }
            g.frame.uploads.clear();
        }
    }
}
