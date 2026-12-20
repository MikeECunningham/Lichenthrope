//! Test-only adapter. Emit canonical words for each intermediate instead
//! of hashing object padding, allocator addresses or pool free lists.
#![allow(dead_code, unused_imports)]

#[path = "../../game/src/ai/bake/mod.rs"]
mod bake;
use bake::*;
type V = [f32; 3];

#[repr(C)]
struct Source {
    width: i32,
    depth: i32,
    height: i32,
    climb: i32,
    radius: i32,
    size: f32,
    rise: f32,
    slope: f32,
    low: V,
    high: V,
    vertices: *const [V; 3],
    count: i32,
    scenario: i32,
}

unsafe extern "C" {
    fn inspect(stage: i32, data: *const u32, n: usize);
}
fn emit(stage: i32, data: Vec<u32>) {
    unsafe { inspect(stage, data.as_ptr(), data.len()) }
}
fn spans(stage: i32, s: &Solid) {
    let mut out = Vec::new();
    for column in &s.columns {
        out.push(column.len() as u32);
        for span in column {
            out.push(span.low as u32 | ((span.high as u32) << 13) | (u32::from(span.area) << 26));
        }
    }
    emit(stage, out)
}
fn floors(stage: i32, field: &Compact) {
    let mut out = vec![
        field.floors.len() as u32,
        field.max_distance.into(),
        field.max_regions.into(),
        field.border as u32,
    ];
    for c in &field.columns {
        out.push(c.first as u32 | (c.count as u32) << 24)
    }
    for (i, floor) in field.floors.iter().enumerate() {
        out.push(u32::from(floor.y) | (u32::from(floor.region) << 16));
        let mut bits = u32::from(floor.clearance) << 24;
        for (d, link) in floor.links.iter().enumerate() {
            bits |= u32::from(*link) << (6 * d)
        }
        out.push(bits);
        out.push(u32::from(floor.area));
        out.push(field.distance.get(i).copied().unwrap_or(0).into());
    }
    emit(stage, out)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn bake_trace(input: &Source) {
    let g = Grid {
        width: input.width as usize,
        depth: input.depth as usize,
        low: input.low,
        high: input.high,
        size: input.size,
        rise: input.rise,
    };
    let mut s = Solid::new(g).unwrap();
    let triangles = unsafe { std::slice::from_raw_parts(input.vertices, input.count as usize) };
    let (height, climb) = (input.height, input.climb);
    let mut areas = Vec::new();
    for &points in triangles {
        let area = if walkable(points, input.slope) { 63 } else { 0 };
        areas.push(area as u32);
        s.rasterize(points, area, climb);
    }
    emit(0, areas);
    spans(1, &s);
    s.obstacles(climb);
    spans(2, &s);
    s.ledges(height, climb);
    spans(3, &s);
    s.headroom(height);
    spans(4, &s);
    let mut field = s.compact(height, climb);
    floors(5, &field);
    field.erode(input.radius);
    floors(6, &field);
    let volume = [[3., 4.], [4., 14.], [12., 17.], [17., 9.], [15., 1.]].map(|[x, z]| {
        [
            input.low[0] + x * input.size,
            0.,
            input.low[2] + z * input.size,
        ]
    });
    field.mark(
        &volume,
        -1.0,
        1.75,
        if input.scenario % 3 == 0 { 0 } else { 5 },
    );
    floors(7, &field);
    field.distance_field();
    floors(8, &field);
    let trial = input.scenario as usize;
    let (border, minimum, merge) = (trial % 4, trial % 16, (trial * 27) % 96);
    assert!(field.monotone(border, minimum, merge));
    floors(9, &field);
    assert!(field.watershed(border, minimum, merge));
    floors(10, &field);
    let outlines = field.contours(
        0.4 * (trial % 6) as f32,
        ((trial * 7) % 14 + trial % 4) as i32,
    );
    let mut out = vec![
        outlines.contours.len() as u32,
        outlines.grid.width as u32,
        outlines.grid.depth as u32,
    ];
    for c in &outlines.contours {
        out.extend([
            c.region as u32,
            c.area as u32,
            c.vertices.len() as u32,
            c.raw.len() as u32,
        ]);
        out.extend(c.vertices.iter().chain(&c.raw).flatten().map(|&v| v as u32));
    }
    emit(11, out);
    let nvp = 3 + trial / 4 % 4;
    let mesh = outlines.mesh(nvp).unwrap();
    let mut out = vec![mesh.vertices.len() as u32, mesh.areas.len() as u32];
    out.extend(mesh.vertices.iter().flatten().map(|&v| v as u32));
    for (i, p) in mesh.polygons.chunks_exact(nvp * 2).enumerate() {
        out.extend([mesh.regions[i] as u32, mesh.areas[i] as u32]);
        out.extend(p.iter().map(|&v| v as u32));
    }
    emit(12, out);
    let spacing = input.size * (1 + trial % 7) as f32;
    let accuracy = input.rise * (trial % 5) as f32 * 0.5;
    let detail = mesh.detail(&field, spacing, accuracy).unwrap();
    let mut out = vec![
        detail.parts.len() as u32,
        detail.vertices.len() as u32,
        detail.triangles.len() as u32,
    ];
    out.extend(detail.parts.iter().flatten().copied());
    out.extend(detail.vertices.iter().flatten().map(|&v| v.to_bits()));
    out.extend(detail.triangles.iter().flatten().map(|&v| v as u32));
    emit(13, out);
}
