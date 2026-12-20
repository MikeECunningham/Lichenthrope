use super::{Grid, LIMIT, M, Result, Roots, V, attr, fixed, read};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use std::{collections::BTreeMap, path::Path};

pub(super) struct Transform {
    pub pos: V,
    pub(crate) basis: [[i64; 3]; 3],
}

impl Transform {
    pub fn parse(tag: &BytesStart<'_>) -> Result<Self> {
        let number = |key: &str, default: i32| -> Result<i32> {
            match attr(tag, key) {
                None => Ok(default),
                Some(s) => {
                    fixed(&s).ok_or_else(|| format!("Invalid transform component {key}={s}"))
                }
            }
        };
        let pos = V::new(number("t0", 0)?, number("t1", 0)?, number("t2", 0)?);
        let scale = [number("s0", M)?, number("s1", M)?, number("s2", M)?];
        let rot = |k: &str, d| -> Result<i64> {
            let n = number(k, d)?;
            if n.abs() > M + 16 {
                return Err("Invalid rotation".into());
            }
            Ok(n as i64)
        };
        let m = i64::from(M);
        let mut basis = if attr(tag, "q3").is_some() || attr(tag, "q0").is_some() {
            // Legacy exports store three components. Their redundant
            // matrix may contain #IND from roundoff near a half turn.
            let (x, y, z) = (rot("q0", 0)?, rot("q1", 0)?, rot("q2", 0)?);
            let inferred = (m * m - x * x - y * y - z * z).max(0).isqrt();
            let w = rot("q3", inferred as i32)?;
            let sq = x * x + y * y + z * z + w * w;
            if sq == 0 {
                return Err("Degenerate quaternion".into());
            }
            [
                [
                    sq - 2 * (y * y + z * z),
                    2 * (x * y - z * w),
                    2 * (x * z + y * w),
                ],
                [
                    2 * (x * y + z * w),
                    sq - 2 * (x * x + z * z),
                    2 * (y * z - x * w),
                ],
                [
                    2 * (x * z - y * w),
                    2 * (y * z + x * w),
                    sq - 2 * (x * x + y * y),
                ],
            ]
            .map(|row| row.map(|v| v * m / sq))
        } else {
            // Older maps store the orientation as a column-major 4x4.
            [
                [rot("r0", M)?, rot("r4", 0)?, rot("r8", 0)?],
                [rot("r1", 0)?, rot("r5", M)?, rot("r9", 0)?],
                [rot("r2", 0)?, rot("r6", 0)?, rot("r10", M)?],
            ]
        };
        for row in &mut basis {
            for (k, s) in row.iter_mut().zip(scale) {
                *k = *k * i64::from(s) / m
            }
        }
        Ok(Self { pos, basis })
    }

    fn apply(&self, v: V) -> V {
        let [x, y, z] = self.basis.map(|[a, b, c]| {
            let t = (a * i64::from(v.x) + b * i64::from(v.y) + c * i64::from(v.z)) / i64::from(M);
            t.clamp(-i64::from(LIMIT), i64::from(LIMIT)) as i32
        });
        self.pos + V::new(x, y, z)
    }
}

#[derive(Default)]
struct Mesh {
    points: Vec<V>,
    tris: Vec<[usize; 3]>,
}

impl Mesh {
    fn parse(path: &Path, faces: bool) -> Result<Self> {
        let bytes = read(path, 64 << 20)?;
        let source = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
        let mut m = Mesh::default();
        for line in source.lines() {
            let mut it = line.split_ascii_whitespace();
            match it.next() {
                Some("v") => {
                    let mut coord = || it.next().and_then(fixed).ok_or("Invalid OBJ vertex");
                    m.points.push(V::new(coord()?, coord()?, coord()?));
                }
                Some("f") if faces => {
                    let mut face = it.take_while(|s| !s.starts_with('#')).map(|v| {
                        let index = v.split('/').next()?.parse::<i64>().ok()?;
                        let len = m.points.len() as i64;
                        let i = if index < 0 { len + index } else { index - 1 };
                        (i >= 0 && i < len).then_some(i as usize)
                    });
                    let a = face.next().flatten().ok_or("Invalid OBJ face")?;
                    let mut b = face.next().flatten().ok_or("Invalid OBJ face")?;
                    for vertex in face {
                        let c = vertex.ok_or("Invalid OBJ face")?;
                        m.tris.push([a, b, c]);
                        b = c;
                    }
                }
                _ => {}
            }
        }
        Ok(m)
    }

    fn bounds(&self) -> Option<(V, V)> {
        let mut lo = *self.points.first()?;
        let mut hi = lo;
        for p in &self.points {
            lo = V::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = V::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        Some((lo, hi))
    }

    fn object(roots: &Roots, file: &str) -> Result<Option<Self>> {
        let Some(xml) = roots.find(file, ".xml") else {
            return Ok(None);
        };
        let source = read(&xml, 4 << 20)?;
        let mut reader = Reader::from_reader(source.as_slice());
        let mut model = String::new();
        loop {
            match reader.read_event().map_err(|e| e.to_string())? {
                Event::Start(tag) if tag.name().as_ref() == b"Model" => {
                    model = reader
                        .read_text(tag.name())
                        .map_err(|e| e.to_string())?
                        .decode()
                        .map_err(|e| e.to_string())?
                        .trim()
                        .to_string();
                }
                Event::Start(tag) | Event::Empty(tag) if tag.name().as_ref() == b"flags" => {
                    if ["no_collision", "bush_collision"]
                        .into_iter()
                        .any(|k| attr(&tag, k).as_deref() == Some("true"))
                    {
                        return Ok(None);
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        let Some(path) = roots.find(&model, ".obj") else {
            return Ok(None);
        };
        let collision = ["_col.obj", "_COL.obj"].into_iter().find_map(|suffix| {
            roots.find(&format!("{}{}", &model[..model.len() - 4], suffix), ".obj")
        });
        let original = Self::parse(&path, collision.is_none())?;
        let Some((min, max)) = original.bounds() else {
            return Ok(None);
        };
        // EnvObject centers collision vertices on the visual mesh's old center.
        let origin = (min + max).scale(1, 2);
        let mut mesh = if let Some(hull) = collision {
            Self::parse(&hull, true)?
        } else {
            original
        };
        for p in &mut mesh.points {
            *p = *p - origin;
        }
        Ok(Some(mesh))
    }
}

impl Grid {
    pub fn objects(
        &mut self,
        objects: &BTreeMap<String, Vec<Transform>>,
        roots: &Roots,
    ) -> Result<()> {
        // Grouping by object path bounds live mesh memory and avoids sorting
        // instances by file timestamps or loading order.
        let mut budget = 30_000_000usize;
        for (file, instances) in objects {
            let Some(mesh) = Mesh::object(roots, file).map_err(|e| format!("{file}: {e}"))? else {
                continue;
            };
            let Some((lo, hi)) = mesh.bounds() else {
                continue;
            };
            for tf in instances {
                let mut clip = [true; 4];
                for x in [lo.x, hi.x] {
                    for y in [lo.y, hi.y] {
                        for z in [lo.z, hi.z] {
                            let p = tf.apply(V::new(x, y, z));
                            let (i, j) = self.cell(p);
                            clip[0] &= i < 0;
                            clip[1] &= i >= super::grid::SIDE;
                            clip[2] &= j < 0;
                            clip[3] &= j >= super::grid::SIDE;
                        }
                    }
                }
                if clip.contains(&true) {
                    continue;
                }
                budget = budget
                    .checked_sub(mesh.tris.len())
                    .ok_or("Over 30 million input triangles")?;
                let points = mesh.points.iter().map(|p| tf.apply(*p)).collect::<Vec<_>>();
                for &[a, b, c] in &mesh.tris {
                    self.triangle(points[a], points[b], points[c]);
                }
                if let Some(min_y) = points.iter().map(|p| p.y).min() {
                    self.finish_object(min_y);
                }
            }
        }
        Ok(())
    }
}
