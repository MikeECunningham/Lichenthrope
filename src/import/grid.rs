use super::{Arena, M, Result, Scene, V, read};
use crate::model::Block;
use std::{io::Cursor, path::Path};

// A bounded window limits the cost of physics and checkpoint storage on
// levels where 99% of the 1 km terrain is distant scenery.
pub(super) const SIDE: i32 = 48;
const Q: i32 = M / 4;
const VOID: i32 = i32::MIN;
const CLEARANCE: i32 = 2 * M;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Span {
    low: i32,
    high: i32,
}
const EMPTY: Span = Span {
    low: i32::MAX,
    high: VOID,
};

/// PNG sample used at an integer world coordinate. Overgrowth first flips
/// the decoded PNG (assetpreload.cpp), then flips the *resampled* rows
/// (HeightmapImage::LoadData). For a 1024 map this reads row 512 + z.
/// Larger maps select the last row of each downsampled group, not the first.
pub fn heightmap_texel(x: i32, z: i32, width: u32, height: u32) -> (u32, u32) {
    let x = x.clamp(-512, 511);
    let z = z.clamp(-512, 511);
    let col = ((512 + x) as u64 * u64::from(width) / 1024) as u32;
    let flipped = ((511 - z) as u64 * u64::from(height) / 1024) as u32;
    (col, height.saturating_sub(1 + flipped))
}

fn height(y: i32) -> i32 {
    (y + Q / 2).div_euclid(Q) * Q
}

fn insert(column: &mut Vec<Span>, mut item: Span) {
    // Union is associative. A narrow crack cannot fit a standing actor so
    // fill it too. Avoid retaining a list of all triangles in dense cells.
    let first = column.partition_point(|v| v.high.saturating_add(CLEARANCE) <= item.low);
    let mut last = first;
    while last < column.len() && item.high.saturating_add(CLEARANCE) > column[last].low {
        item.low = item.low.min(column[last].low);
        item.high = item.high.max(column[last].high);
        last += 1;
    }
    if first == last {
        column.insert(first, item)
    } else {
        column[first] = item;
        column.drain(first + 1..last);
    }
}

pub(super) struct Grid {
    origin: V,
    vertical: bool,
    step: i32,
    columns: Vec<Vec<Span>>,
    mesh: Vec<Span>,
    touched: Vec<usize>,
}

fn index(i: i32, j: i32) -> usize {
    (j * SIDE + i) as usize
}
fn dist(p: V, q: V) -> i32 {
    (p - q).flat().len()
}
impl Grid {
    pub fn new(scene: &Scene) -> Self {
        let focus = scene
            .players
            .first()
            .or(scene.spawns.first())
            .or(scene.bots.first())
            .copied()
            .unwrap_or_default();
        let mut lo = focus;
        let mut hi = focus;
        for &p in scene
            .players
            .iter()
            .chain(&scene.spawns)
            .chain(&scene.goals)
            .chain(&scene.bots)
        {
            let x = hi.x.max(p.x) - lo.x.min(p.x);
            let z = hi.z.max(p.z) - lo.z.min(p.z);
            if x.max(z) > 80 * M {
                continue;
            }
            lo.x = lo.x.min(p.x);
            lo.z = lo.z.min(p.z);
            hi.x = hi.x.max(p.x);
            hi.z = hi.z.max(p.z);
        }
        // A parkour start often has only one marker. The next tower can
        // lie outside a 48 m window even when its landing is at our height.
        // Include nearby tall structures without shifting past the start.
        let mut towers = 0;
        let (mut wide_lo, mut wide_hi) = (lo, hi);
        if scene.bots.is_empty() && scene.players.len() == 1 && scene.goals.is_empty() {
            for tf in scene.static_objects.values().flatten() {
                let p = tf.pos;
                if p.y > focus.y + 24 * M && (24 * M..60 * M).contains(&dist(p, focus)) {
                    towers += 1;
                    wide_lo.x = wide_lo.x.min(p.x);
                    wide_lo.z = wide_lo.z.min(p.z);
                    wide_hi.x = wide_hi.x.max(p.x);
                    wide_hi.z = wide_hi.z.max(p.z);
                }
            }
        }
        let vertical = towers >= 3;
        if vertical {
            // Retain the eight-metre margin around authored starts. A
            // decorative tower on the other side must not clip them.
            let extend = |a: i32, b: i32| a.min(b + 80 * M);
            wide_hi.x = extend(wide_hi.x, lo.x);
            wide_hi.z = extend(wide_hi.z, lo.z);
            wide_lo.x = wide_lo.x.max(hi.x - 80 * M);
            wide_lo.z = wide_lo.z.max(hi.z - 80 * M);
            lo = wide_lo;
            hi = wide_hi;
        }
        let step = if vertical || (hi.x - lo.x).max(hi.z - lo.z) > 36 * M {
            2 * M
        } else {
            M
        };
        let mut grid = Self::around((lo + hi).scale(1, 2), step);
        grid.vertical = vertical;
        grid
    }
    pub fn around(center: V, step: i32) -> Self {
        let corner = |c: i32| c.div_euclid(M) * M - SIDE / 2 * step;
        let origin = V::new(corner(center.x), center.y, corner(center.z));
        Self {
            origin,
            vertical: false,
            step,
            columns: vec![Vec::new(); (SIDE * SIDE) as usize],
            mesh: vec![EMPTY; (SIDE * SIDE) as usize],
            touched: Vec::new(),
        }
    }
    pub fn cell(&self, p: V) -> (i32, i32) {
        (
            (p.x - self.origin.x).div_euclid(self.step),
            (p.z - self.origin.z).div_euclid(self.step),
        )
    }
    fn center(&self, i: i32, j: i32) -> V {
        V::new(
            self.origin.x + self.step * i + self.step / 2,
            0,
            self.origin.z + self.step * j + self.step / 2,
        )
    }
    // Accumulate all intersections with one transformed object before
    // comparing it to terrain and unrelated solids. A roof and floor can be
    // separate objects even if they reference the same OBJ.
    fn put(&mut self, i: i32, j: i32, y: i32) {
        let n = index(i, j);
        let hit = &mut self.mesh[n];
        if hit.high == VOID {
            self.touched.push(n);
        }
        let y = height(y);
        hit.high = hit.high.max(y);
        hit.low = hit.low.min(y);
    }
    pub fn finish_object(&mut self, min_y: i32) {
        for n in self.touched.drain(..) {
            let mut span = std::mem::replace(&mut self.mesh[n], EMPTY);
            if span.low == span.high {
                // Open-sided rock meshes frequently have only a cap. Keep
                // them solid down to the mesh foot instead of punching a
                // tunnel through the spire. A planar deck gets one quantum.
                span.low = height(min_y).min(span.high - Q);
            }
            insert(&mut self.columns[n], span);
        }
    }

    pub fn terrain(&mut self, path: &Path) -> Result<()> {
        let bytes = read(path, 64 << 20)?;
        let mut reader = png::Decoder::new(Cursor::new(bytes))
            .read_info()
            .map_err(|e| e.to_string())?;
        let info = reader.info();
        if info.color_type != png::ColorType::Grayscale
            || info.bit_depth != png::BitDepth::Sixteen
            || info.width != info.height
            || info.width > 8192
        {
            return Err("Expected a square grayscale 16-bit terrain PNG up to 8192 pixels".into());
        }
        let n = info.width as usize;
        let mut pixels = vec![0u8; n * n * 2];
        reader.next_frame(&mut pixels).map_err(|e| e.to_string())?;
        // Terrain scales samples by 1/160 and subtracts kHeightMapHeight.
        let sample = |x: i32, z: i32| -> i32 {
            let (col, row) = heightmap_texel(x, z, n as u32, n as u32);
            let idx = (row as usize * n + col as usize) * 2;
            u16::from_be_bytes([pixels[idx], pixels[idx + 1]]) as i32 * M / 160 - 140 * M
        };
        for j in 0..SIDE {
            for i in 0..SIDE {
                let p = self.center(i, j);
                let (x, z) = (p.x.div_euclid(M), p.z.div_euclid(M));
                if !(-512..512).contains(&x) || !(-512..512).contains(&z) {
                    continue;
                }
                let y = if self.step == M {
                    (sample(x, z) + sample(x + 1, z) + sample(x, z + 1) + sample(x + 1, z + 1)) / 4
                } else {
                    sample(x, z)
                };
                insert(
                    &mut self.columns[index(i, j)],
                    Span {
                        low: VOID,
                        high: height(y),
                    },
                );
            }
        }
        Ok(())
    }

    // Rasterize the OBJ's xz projection with integer edge functions. A single
    // bounding box per mesh would turn whole arenas into solid walls.
    pub fn triangle(&mut self, a: V, b: V, c: V) {
        let cross = |u: V, v: V| i64::from(u.x) * i64::from(v.z) - i64::from(u.z) * i64::from(v.x);
        let area = cross(b - a, c - a);
        if area == 0 {
            return;
        }
        let (ax, az) = self.cell(a);
        let (bx, bz) = self.cell(b);
        let (cx, cz) = self.cell(c);
        for j in az.min(bz).min(cz).max(0)..=az.max(bz).max(cz).min(SIDE - 1) {
            for i in ax.min(bx).min(cx).max(0)..=ax.max(bx).max(cx).min(SIDE - 1) {
                let p = self.center(i, j);
                let w = cross(b - p, c - p);
                let u = cross(c - p, a - p);
                let v = area - w - u;
                if w.min(u).min(v) < 0 && w.max(u).max(v) > 0 {
                    continue;
                }
                let h = (i128::from(w) * i128::from(a.y)
                    + i128::from(u) * i128::from(b.y)
                    + i128::from(v) * i128::from(c.y))
                    / i128::from(area);
                self.put(i, j, h as i32);
            }
        }
    }

    fn sites(&self) -> (Vec<V>, Vec<V>) {
        let mut all = vec![];
        let mut safe = vec![];
        for j in 0..SIDE {
            for i in 0..SIDE {
                for span in &self.columns[index(i, j)] {
                    let y = span.high;
                    let mut p = self.center(i, j);
                    p.y = y;
                    all.push(p);
                    if i > 0
                        && j > 0
                        && i < SIDE - 1
                        && j < SIDE - 1
                        && (j - 1..=j + 1).all(|z| {
                            (i - 1..=i + 1).all(|x| {
                                self.columns[index(x, z)]
                                    .iter()
                                    .any(|b| b.high.abs_diff(y) <= M as u32 / 2)
                            })
                        })
                    {
                        safe.push(p);
                    }
                }
            }
        }
        (all, safe)
    }

    fn blocks(mut self, base: i32) -> Vec<Block> {
        for column in &mut self.columns {
            if let Some(first) = column.first_mut() {
                first.low = base;
            }
        }
        let mut result = Vec::new();
        // Merge only rectangles with identical floors AND undersides. Both
        // levels of a bridge stay walkable and adjacent roofs share boxes.
        for j in 0..SIDE {
            for i in 0..SIDE {
                while let Some(span) = self.columns[index(i, j)].pop() {
                    let mut x = i + 1;
                    while x < SIDE && self.columns[index(x, j)].contains(&span) {
                        x += 1
                    }
                    let mut z = j + 1;
                    while z < SIDE && (i..x).all(|k| self.columns[index(k, z)].contains(&span)) {
                        z += 1
                    }
                    for r in j..z {
                        for c in i..x {
                            self.columns[index(c, r)].retain(|b| *b != span);
                        }
                    }
                    result.push(Block {
                        min: V::new(
                            self.origin.x + i * self.step,
                            span.low,
                            self.origin.z + j * self.step,
                        ),
                        max: V::new(
                            self.origin.x + x * self.step,
                            span.high,
                            self.origin.z + z * self.step,
                        ),
                    });
                }
            }
        }
        result
    }

    pub fn finish(self, scene: Scene) -> Result<Arena> {
        let (all, safe) = self.sites();
        if all.is_empty() {
            return Err("No usable terrain or model surfaces near the spawn".into());
        }
        // Prefer a terrace with at least a cell of clearance all around.
        // On narrow authored platforms, a cell at the requested location
        // beats a broad surface far away or on the floor of a ravine.
        let nearest = |p: V| -> V {
            *safe
                .iter()
                .map(|q| (q, 0))
                .chain(all.iter().map(|q| (q, 3 * M)))
                .min_by_key(|&(&q, penalty)| (q - p).len() + penalty)
                .unwrap()
                .0
        };
        let center = self.center(SIDE / 2, SIDE / 2) + V::new(0, self.origin.y, 0);
        let mut spawns = vec![];
        for &p in scene.players.iter().chain(&scene.spawns).chain(&scene.bots) {
            let q = nearest(p);
            if (spawns.is_empty() || (p - q).len() <= 6 * M)
                && spawns.iter().all(|&r| dist(q, r) >= 4 * M)
            {
                spawns.push(q)
            }
        }
        if spawns.is_empty() {
            spawns.push(nearest(center))
        }
        let first = spawns[0];
        let vertical =
            self.vertical && scene.players.len() == 1 && all.iter().any(|p| p.y < first.y - 24 * M);
        let stride_limit = if vertical { 5 } else { 2 };
        let rise = if vertical { 3 * M } else { 2 * M };
        let separation = if vertical { 42 * M } else { 24 * M };
        // Approximate jump connectivity, ignoring isolated surfaces high
        // overhead. On vertical courses, a sustained rabbit leap can
        // clear gaps of up to four coarse cells (eight metres).
        // Track the exact layer visited; reaching a point underneath a
        // bridge does not make its deck accessible. Ignore jumps that would
        // intersect the underside of a platform.
        let mut connected: Vec<_> = self
            .columns
            .iter()
            .map(|col| vec![false; col.len()])
            .collect();
        let layer = |p: V| {
            let (x, z) = self.cell(p);
            let k = self.columns[index(x, z)]
                .iter()
                .position(|b| b.high == p.y)
                .unwrap();
            (x, z, k)
        };
        let (sx, sz, k) = layer(first);
        connected[index(sx, sz)][k] = true;
        let mut frontier = vec![(sx, sz, k)];
        while let Some((i, j, k)) = frontier.pop() {
            let col = &self.columns[index(i, j)];
            let here = col[k].high;
            let overhead = col.get(k + 1).map_or(i32::MAX, |b| b.low);
            for (di, dj) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let mut limit = overhead;
                for stride in 1..=stride_limit {
                    let (x, z) = (i + di * stride, j + dj * stride);
                    if !(0..SIDE).contains(&x) || !(0..SIDE).contains(&z) {
                        break;
                    }
                    let n = index(x, z);
                    let next = &self.columns[n];
                    let mut found = false;
                    for (l, band) in next.iter().enumerate() {
                        let ceil = next.get(l + 1).map_or(i32::MAX, |b| b.low);
                        if band.high.abs_diff(here) <= rise as u32
                            && limit.min(ceil) >= band.high.max(here) + CLEARANCE
                        {
                            if !connected[n][l] {
                                connected[n][l] = true;
                                frontier.push((x, z, l));
                            }
                            found = true;
                        }
                    }
                    if found {
                        break;
                    }
                    // A missing cell or a drop can be jumped. A wall cannot.
                    if next
                        .iter()
                        .any(|b| b.high > here && b.low < here + CLEARANCE)
                    {
                        break;
                    }
                    if let Some(b) = next.iter().find(|b| b.low >= here + CLEARANCE) {
                        limit = limit.min(b.low);
                    }
                }
            }
        }
        let reachable = |p: V| {
            let (x, z, k) = layer(p);
            connected[index(x, z)][k]
        };
        let candidates = || {
            safe.iter()
                .map(|&p| (p, 0))
                .chain(all.iter().map(|&p| (p, 5 * M)))
        };
        let mut best = spawns
            .iter()
            .copied()
            .skip(1)
            .filter(|&q| dist(first, q) > 10 * M)
            .min_by_key(|&q| (!reachable(q), 2 * (first.y - q.y).abs() - dist(first, q)));
        if vertical || best.is_none_or(|q| !reachable(q)) {
            best = candidates()
                .filter(|&(p, _)| dist(first, p) >= 6 * M)
                .min_by_key(|&(p, penalty)| {
                    (
                        !reachable(p),
                        penalty + (dist(first, p) - separation).abs() + 2 * (first.y - p.y).abs(),
                    )
                })
                .map(|(p, _)| p)
                .or(best);
        }
        if let Some(p) = best {
            spawns.retain(|&q| q == first || dist(q, p) > 3 * M);
            spawns.insert(1, p);
        }
        // A story tile can be just one small landing. The combined
        // chapter chooses its cast placements once all tiles are merged.
        if spawns.len() < 2 && scene.single_spawn {
            spawns.push(first);
        }
        if spawns.len() < 2 {
            return Err("Not enough walkable space for two spawns".into());
        }
        let middle = (first + spawns[1]).scale(1, 2);
        let mut goals = Vec::new();
        for &p in &scene.goals {
            let q = nearest(p);
            if (q - p).len() <= 6 * M && !goals.contains(&q) {
                goals.push(q)
            }
        }
        if goals.is_empty() {
            let side = spawns[1] - first;
            // On a narrow vertical course, span the playable route rather than
            // pushing the two outlying zones over either side of the canyon.
            let delta = if vertical {
                side.scale(1, 3)
            } else {
                V::new(side.z, 0, -side.x).unit().scale(9, 1)
            };
            for target in [middle, middle + delta, middle - delta] {
                if let Some((point, _)) = candidates()
                    .filter(|&(p, _)| goals.iter().all(|&r| dist(p, r) >= 7 * M))
                    .min_by_key(|&(p, penalty)| {
                        (
                            !reachable(p),
                            (p - target).len()
                                + if vertical {
                                    penalty / 3 + (p.y - target.y).abs()
                                } else {
                                    penalty
                                },
                        )
                    })
                {
                    goals.push(point)
                }
            }
        }
        let mut pickups = Vec::new();
        for (pos, item) in scene.pickups {
            let (x, z) = self.cell(pos);
            if (0..SIDE).contains(&x)
                && (0..SIDE).contains(&z)
                && let Some(band) = self.columns[index(x, z)]
                    .iter()
                    .min_by_key(|b| pos.y.abs_diff(b.high))
                && pos.y.abs_diff(band.high) <= 4 * M as u32
            {
                pickups.push((V::new(pos.x, band.high, pos.z), item))
            }
        }
        let bottom = all.iter().map(|p| p.y).min().unwrap() - 4 * M;
        let blocks = self.blocks(bottom);
        Ok(Arena {
            paths: scene.paths,
            patrol_starts: scene.patrol_starts,
            water: scene.water,
            rigs: Default::default(),
            attacks: Vec::new(),
            placements: vec![],
            source: String::new(),
            name: scene.name,
            spawns,
            goals,
            pickups,
            blocks: blocks.into(),
            void_y: bottom - 6 * M,
        })
    }
}
