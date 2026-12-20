//! Overdone's VoxellizeMesh is an editor overlay, separate from the Recast bake.
//! Keep its strict inside-plane convention, face order within a column, and
//! Z-major draw order. A column can contain repeated hits from adjacent faces.
use std::collections::BTreeMap;

type Point = [f32; 3];
type Plan = [f32; 2];
const SIZE: f32 = 0.5;

#[derive(Default, Debug, PartialEq)]
pub(crate) struct Lines {
    pub(crate) coordinates: Vec<f32>,
    pub(crate) indices: Vec<u32>,
}

impl Lines {
    fn corner(&mut self, pos: Point) -> Option<()> {
        for axis in 0..3 {
            let index = u32::try_from(self.coordinates.len() / 3).ok()?;
            let mut end = pos;
            end[axis] += SIZE;
            self.indices.extend([index, index.checked_add(1)?]);
            self.coordinates.extend(pos);
            self.coordinates.extend(end);
        }
        Some(())
    }
}

fn interval(points: &[Plan], axis: Plan) -> Plan {
    let project = |p: Plan| p[0] * axis[0] + p[1] * axis[1];
    let mut range = [project(points[0]); 2];
    for &point in &points[1..] {
        let v = project(point);
        if v < range[0] {
            range[0] = v;
        }
        if v > range[1] {
            range[1] = v;
        }
    }
    range
}

fn intersects(corners: &[Plan; 4], triangle: &[Plan; 3]) -> bool {
    let normals = (0..3).map(|i| {
        let a = triangle[i];
        let b = triangle[(i + 1) % 3];
        [-(b[1] - a[1]), b[0] - a[0]]
    });
    [[1., 0.], [0., 1.]].into_iter().chain(normals).all(|axis| {
        let [low, high] = interval(corners, axis);
        let [a, b] = interval(triangle, axis);
        !(high < a || low > b)
    })
}

fn clip(input: &[Point], output: &mut Vec<Point>, normal: Point, d: f32) {
    output.clear();
    let offset = |p: Point| p[0] * normal[0] + p[1] * normal[1] + p[2] * normal[2] - d;
    for (i, &a) in input.iter().enumerate() {
        let b = input[(i + 1) % input.len()];
        let fa = offset(a);
        let fb = offset(b);
        if fa > 0. {
            output.push(a);
        }
        if (fa > 0.) != (fb > 0.) {
            let t = fa / (fa - fb);
            output.push(std::array::from_fn(|j| a[j] * (1. - t) + b[j] * t));
        }
    }
}

fn projected_range(
    triangle: &[Point; 3],
    axis: usize,
    base: Point,
) -> Option<std::ops::RangeInclusive<i32>> {
    let mut low = triangle[0][axis];
    let mut high = low;
    for vertex in &triangle[1..] {
        let x = vertex[axis];
        if x < low {
            low = x;
        }
        if x > high {
            high = x;
        }
    }
    let start = (low - base[axis]) / SIZE;
    let end = (high - base[axis]) / SIZE;
    (end < i32::MAX as f32).then_some(start as i32..=end as i32)
}

pub(crate) fn draw(faces: &[u32], vertices: &[f32]) -> Option<Lines> {
    let (vertices, tail) = vertices.as_chunks::<3>();
    let (faces, rest) = faces.as_chunks::<3>();
    if !tail.is_empty() || !rest.is_empty() || faces.is_empty() {
        return None;
    }
    let mut base = *vertices.first()?;
    for point in vertices {
        for j in 0..3 {
            if !point[j].is_finite() {
                return None;
            }
            if point[j] <= base[j] {
                base[j] = point[j];
            }
        }
    }
    let world = |i: i32, axis: usize| (i as f32) * SIZE + base[axis];
    let mut columns: BTreeMap<(i32, i32), Vec<i32>> = BTreeMap::new();
    let mut scratch = Vec::with_capacity(8);
    let mut clipped = Vec::with_capacity(8);
    for &[a, b, c] in faces {
        let tri = [
            *vertices.get(a as usize)?,
            *vertices.get(b as usize)?,
            *vertices.get(c as usize)?,
        ];
        let flat = tri.map(|[x, _, z]| [x, z]);
        let xs = projected_range(&tri, 0, base)?;
        let zs = projected_range(&tri, 2, base)?;
        for z in zs {
            let (bottom, top) = (world(z, 2), world(z + 1, 2));
            for x in xs.clone() {
                let (left, right) = (world(x, 0), world(x + 1, 0));
                let corners = [[left, bottom], [right, bottom], [left, top], [right, top]];
                if !intersects(&corners, &flat) {
                    continue;
                }
                clip(&tri, &mut scratch, [1., 0., 0.], left);
                clip(&scratch, &mut clipped, [-1., 0., 0.], -right);
                clip(&clipped, &mut scratch, [0., 0., 1.], bottom);
                clip(&scratch, &mut clipped, [0., 0., -1.], -top);
                // The original preview emits only the lower surface of the
                // clipped interval, even for a steep or vertical triangle.
                if let Some(y) = clipped
                    .iter()
                    .map(|v| v[1])
                    .reduce(|a, b| if b < a { b } else { a })
                {
                    columns
                        .entry((z, x))
                        .or_default()
                        .push(((y - base[1]) / SIZE) as i32);
                }
            }
        }
    }
    let mut lines = Lines::default();
    for ((z, x), heights) in columns {
        for y in heights {
            lines.corner([world(x, 0), world(y, 1), world(z, 2)])?;
        }
    }
    Some(lines)
}

#[cfg(test)]
mod tests {
    use super::draw;

    #[test]
    fn overlays_are_z_major_with_stable_layer_order() {
        let v = [
            0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 2., 0., 1., 2., 0., 0., 2., 1.,
        ];
        let result = draw(&[3, 4, 5, 0, 1, 2], &v).unwrap();
        let starts = result
            .coordinates
            .as_chunks::<18>()
            .0
            .iter()
            .map(|v| [v[0], v[1], v[2]])
            .collect::<Vec<_>>();
        assert_eq!(
            starts,
            [
                [0., 2., 0.],
                [0., 0., 0.],
                [0.5, 2., 0.],
                [0.5, 0., 0.],
                [0., 2., 0.5],
                [0., 0., 0.5]
            ]
        );
        assert_eq!(result.indices, (0..36).collect::<Vec<_>>());
    }

    #[test]
    fn empty_invalid_or_open_faces_have_no_unchecked_indexing() {
        assert!(draw(&[], &[]).is_none());
        assert!(draw(&[0, 1, 4], &[0.; 9]).is_none());
        assert!(draw(&[0, 1], &[0.; 9]).is_none());
        assert!(draw(&[0, 1, 2], &[0.; 8]).is_none());
        assert!(draw(&[0, 1, 2], &[f32::INFINITY; 9]).is_none());
        assert!(draw(&[0, 1, 2], &[0.; 9]).unwrap().indices.is_empty());
    }
}
