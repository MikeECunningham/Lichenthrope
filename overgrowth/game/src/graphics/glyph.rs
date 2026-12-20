// SPDX-License-Identifier: Apache-2.0
//! Canvas coordinates use 26.6 pixels with Y pointing up. Text atlases
//! always request an untransformed outline, even after a rotated canvas.
#![forbid(unsafe_code)]
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};
use swash::{
    CacheKey, FontRef,
    scale::{Render, ScaleContext, Source},
    zeno::Transform,
};
use ttf_parser::{Face, GlyphId};

#[derive(Default)]
pub(super) struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub left: i32,
    pub top: i32,
    pixels: Vec<u8>,
}
impl Bitmap {
    pub fn coverage(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return 0;
        }
        self.pixels[y as usize * self.width as usize + x as usize]
    }
    pub fn composite(&self, pixels: &mut [u8], dim: [i32; 2], dest: [i32; 2], color: [u8; 4]) {
        let [width, height] = dim;
        if width <= 0 || height <= 0 || pixels.len() / 4 < width as usize * height as usize {
            return;
        }
        let [x, y] = dest;
        let left = x.max(0);
        let right = x.saturating_add(self.width as i32).min(width);
        if left >= right {
            return;
        }
        let mut ink = color;
        ink[3] = 255;
        // The canvas stores its scanlines from the bottom up. Keep the
        // original 1-based Y coordinates and integer alpha rounding.
        for row in y.max(1)..y.saturating_add(self.height as i32).min(height) {
            let start = ((height - row) as usize * width as usize + left as usize) * 4;
            let src = (row - y) as usize * self.width as usize + (left - x) as usize;
            let len = (right - left) as usize;
            for (pixel, &mask) in pixels[start..start + 4 * len]
                .chunks_exact_mut(4)
                .zip(&self.pixels[src..src + len])
            {
                let a = u32::from(mask) * u32::from(color[3]) / 255;
                for (out, paint) in pixel.iter_mut().zip(ink) {
                    *out = ((u32::from(*out) * (255 - a) + u32::from(paint) * a) / 255) as u8;
                }
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(super) struct Metrics {
    pub width: i64,
    height: i64,
    bearing: [i64; 2],
    pub horizontal: i64,
}
#[derive(Default)]
pub(super) struct Glyph {
    pub bitmap: Bitmap,
    pub advance: [i64; 2],
    pub metrics: Metrics,
}
impl Glyph {
    pub fn include(&self, line: &mut [i32; 6]) {
        let [x, y, left, right, bottom, top] = line;
        let m = &self.metrics;
        let x0 = x.wrapping_add(m.bearing[0] as i32);
        let y0 = y.wrapping_add(m.bearing[1] as i32);
        *left = (*left).min(x0);
        *right = (*right).max(x0.wrapping_add(m.width as i32));
        *bottom = (*bottom).min(y0);
        *top = (*top).max(y0.wrapping_add(m.height as i32));
        *x = x.wrapping_add(self.advance[0] as i32);
        *y = y.wrapping_add(self.advance[1] as i32);
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pen {
    pub matrix: [i64; 4],
    pub origin: [i64; 2],
}
impl Default for Pen {
    fn default() -> Self {
        Self {
            matrix: [65536, 0, 0, 65536],
            origin: [0; 2],
        }
    }
}

struct Font {
    data: Vec<u8>,
    offset: u32,
    key: CacheKey,
}
impl Font {
    fn open(path: &Path) -> Option<Self> {
        let data = std::fs::read(path).ok()?;
        let FontRef { offset, key, .. } = FontRef::from_index(&data, 0)?;
        Face::parse(&data, 0).ok()?;
        Some(Self { data, offset, key })
    }
    fn reference(&self) -> FontRef<'_> {
        FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        }
    }
    fn parsed(&self) -> Face<'_> {
        Face::parse(&self.data, 0).expect("validated immutable face")
    }
}
struct SizedFont {
    source: Arc<Font>,
    size: f32,
    info: [i32; 3],
    scale: f32,
    pen: Pen,
    metrics: HashMap<u32, (GlyphId, Metrics)>,
    kern: HashMap<(u8, u8), i64>,
}
fn fixed(n: f32) -> i64 {
    n.round() as i64 * 64
}
impl SizedFont {
    fn new(source: Arc<Font>, px: i32) -> Self {
        let font = source.parsed();
        let size = px.clamp(1, 1024) as f32;
        let scale = size / f32::from(font.units_per_em());
        let a = f32::from(font.ascender()) * scale;
        let d = f32::from(font.descender()) * scale;
        let h = a - d + f32::from(font.line_gap()) * scale;
        let info = [
            a.ceil() as i32 * 64,
            d.floor() as i32 * 64,
            h.round() as i32 * 64,
        ];
        Self {
            source,
            size,
            scale,
            info,
            pen: Pen::default(),
            metrics: HashMap::new(),
            kern: HashMap::new(),
        }
    }
    fn metrics(&mut self, c: u32) -> (GlyphId, Metrics) {
        if let Some(&entry) = self.metrics.get(&c) {
            return entry;
        }
        let f = self.source.parsed();
        let id = char::from_u32(c)
            .and_then(|ch| f.glyph_index(ch))
            .unwrap_or(GlyphId(0));
        let horizontal = fixed(f32::from(f.glyph_hor_advance(id).unwrap_or_default()) * self.scale);
        let mut m = Metrics {
            horizontal,
            ..Default::default()
        };
        if let Some(b) = f.glyph_bounding_box(id) {
            let x = (f32::from(b.x_min) * self.scale).floor();
            let y = (f32::from(b.y_max) * self.scale).ceil();
            m.bearing = [fixed(x), fixed(y)];
            m.width = fixed((f32::from(b.x_max) * self.scale).ceil() - x);
            m.height = fixed(y - (f32::from(b.y_min) * self.scale).floor());
        }
        if self.metrics.len() < 16384 {
            self.metrics.insert(c, (id, m));
        }
        (id, m)
    }
    fn kerning(&mut self, a: u8, b: u8) -> i64 {
        *self.kern.entry((a, b)).or_insert_with(|| {
            let f = self.source.parsed();
            let (Some(kern), Some(a), Some(b)) = (
                f.tables().kern,
                f.glyph_index(a as char),
                f.glyph_index(b as char),
            ) else {
                return 0;
            };
            let amount = kern
                .subtables
                .into_iter()
                .filter(|s| {
                    s.horizontal && !s.variable && !s.has_cross_stream && !s.has_state_machine
                })
                .find_map(|s| s.glyphs_kerning(a, b))
                .unwrap_or_default();
            fixed(f32::from(amount) * self.scale * (self.size / 25.0).min(1.0))
        })
    }
    fn raster(&self, context: &mut ScaleContext, id: GlyphId, pen: Pen) -> Bitmap {
        let mut scaler = context
            .builder(self.source.reference())
            .size(self.size)
            .hint(true)
            .build();
        let [xx, xy, yx, yy] = pen.matrix.map(|x| x as f32 / 65536.);
        let [x, y] = pen.origin;
        // Split integer translation to retain subpixel precision near the
        // bottom of tall canvases. Pen translation never changes advance.
        let transform = Transform::new(
            xx,
            yx,
            xy,
            yy,
            x.rem_euclid(64) as f32 / 64.,
            y.rem_euclid(64) as f32 / 64.,
        );
        let Some(image) = Render::new(&[Source::Outline])
            .transform(Some(transform))
            .render(&mut scaler, id.0)
        else {
            return Bitmap::default();
        };
        let p = image.placement;
        if image.data.len() != p.width as usize * p.height as usize {
            return Bitmap::default();
        }
        Bitmap {
            width: p.width,
            height: p.height,
            left: p.left.saturating_add((x.div_euclid(64)) as i32),
            top: p.top.saturating_add((y.div_euclid(64)) as i32),
            pixels: image.data,
        }
    }
}

#[derive(Default)]
pub(super) struct Fonts {
    files: HashMap<PathBuf, Arc<Font>>,
    ids: HashMap<(PathBuf, i32), i32>,
    faces: Vec<SizedFont>,
    scale: ScaleContext,
    atlas: HashMap<(i32, u32), Arc<Glyph>>,
    bytes: usize,
}
impl Fonts {
    pub fn load(&mut self, path: &Path) -> Option<()> {
        if !self.files.contains_key(path) {
            self.files
                .insert(path.to_owned(), Arc::new(Font::open(path)?));
        }
        Some(())
    }
    pub fn face(&mut self, path: PathBuf, px: i32) -> Option<i32> {
        let key = (path, px);
        if let Some(id) = self.ids.get(&key) {
            return Some(*id);
        }
        self.load(&key.0)?;
        let id = i32::try_from(self.faces.len()).ok()?;
        self.faces
            .push(SizedFont::new(self.files[&key.0].clone(), px));
        self.ids.insert(key, id);
        Some(id)
    }
    pub fn info(&self, id: i32, kind: u32) -> i32 {
        self.faces
            .get(id as usize)
            .and_then(|f| f.info.get(kind as usize))
            .copied()
            .unwrap_or_default()
    }
    pub fn transform(&mut self, id: i32, pen: Pen) {
        if let Some(f) = self.faces.get_mut(id as usize) {
            f.pen = pen;
        }
    }
    pub fn kerning(&mut self, id: i32, a: u8, b: u8) -> i64 {
        self.faces
            .get_mut(id as usize)
            .map_or(0, |f| f.kerning(a, b))
    }
    pub fn glyph(&mut self, id: i32, c: u32, paint: bool, atlas: bool) -> Arc<Glyph> {
        if atlas && let Some(entry) = self.atlas.get(&(id, c)) {
            return entry.clone();
        }
        let Some(face) = self.faces.get_mut(id as usize) else {
            return Arc::default();
        };
        let pen = if atlas { Pen::default() } else { face.pen };
        let (index, metrics) = face.metrics(c);
        let advance = [pen.matrix[0], pen.matrix[2]]
            .map(|n| (n as f64 * metrics.horizontal as f64 / 65536.0).round() as i64);
        let bitmap = if paint {
            face.raster(&mut self.scale, index, pen)
        } else {
            Bitmap::default()
        };
        let glyph = Arc::new(Glyph {
            bitmap,
            advance,
            metrics,
        });
        if atlas {
            if self.bytes + glyph.bitmap.pixels.len() > 16 << 20 || self.atlas.len() >= 8192 {
                self.bytes = 0;
                self.atlas.clear();
            }
            self.bytes += glyph.bitmap.pixels.len();
            self.atlas.insert((id, c), glyph.clone());
        }
        glyph
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bottom_up_canvas_clips_partial_rows_and_blends() {
        let b = Bitmap {
            width: 3,
            height: 2,
            pixels: vec![255, 0, 255, 64, 128, 255],
            ..Default::default()
        };
        let mut canvas = [0; 24];
        b.composite(&mut canvas, [2, 3], [-1, 1], [255, 0, 255, 255]);
        assert_eq!(&canvas[..8], &[0; 8]);
        assert_eq!(&canvas[8..16], &[128, 0, 128, 128, 255, 0, 255, 255]);
        assert_eq!(&canvas[16..], &[0, 0, 0, 0, 255, 0, 255, 255]);
    }
    #[test]
    fn installed_outlines_metrics_rotated_pen_and_atlas_are_independent() {
        let Some(root) = std::env::var_os("LICH_TEST_GAME") else {
            return;
        };
        let mut fonts = Fonts::default();
        let mut loaded = 0;
        for file in std::fs::read_dir(PathBuf::from(root).join("Data/Fonts"))
            .unwrap()
            .flatten()
        {
            let path = file.path();
            if !matches!(
                path.extension().and_then(|s| s.to_str()),
                Some("otf" | "ttf")
            ) {
                continue;
            }
            let id = fonts.face(path.clone(), 36).unwrap();
            assert_eq!(fonts.face(path.clone(), 36), Some(id));
            assert!(fonts.info(id, 2) > 0);
            let first = fonts.glyph(id, 'A' as u32, true, true);
            assert!(first.bitmap.pixels.iter().any(|&v| v > 0), "{path:?}");
            assert!(first.advance[0] > 0);
            fonts.transform(
                id,
                Pen {
                    matrix: [0, -65536, 65536, 0],
                    origin: [13 * 64, -72 * 64],
                },
            );
            let rotated = fonts.glyph(id, 'A' as u32, true, false);
            assert_eq!(rotated.advance, [0, first.advance[0]]);
            assert!(rotated.bitmap.top < 0);
            for c in "abcdefghijklmnopqrstuvwxyz0123456789 →ÅΩ™你好".chars() {
                let glyph = fonts.glyph(id, c as u32, true, true);
                assert_eq!(glyph.advance[1], 0);
                assert_eq!(
                    glyph.bitmap.pixels.len() as u64,
                    glyph.bitmap.width as u64 * glyph.bitmap.height as u64
                );
            }
            assert!(Arc::ptr_eq(
                &first,
                &fonts.glyph(id, 'A' as u32, true, true)
            ));
            loaded += 1;
        }
        assert!(loaded > 0);
    }
}
