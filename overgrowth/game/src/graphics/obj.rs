//! The Wavefront subset used for both rendering and collision geometry.
//! A quad ABCD becomes ABC, DAC. That winding, the first three corners and
//! the order of the two triangles affect tangents, skinning and contact IDs.
//! Normal and UV streams use the face layout inferred by the first pass.
use std::io::{self, BufRead};

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Stats {
    pub positions: usize,
    pub normals: usize,
    pub uvs: usize,
    pub faces: usize,
    pub objects: usize,
}

// The asset pipeline uses fgets with a 256-byte buffer. A long comment or
// face can span several chunks. Preserve the same boundaries in both passes.
// Neither file paths nor comments have to be UTF-8.
fn records(
    mut input: impl BufRead,
    mut visit: impl FnMut(&[u8], &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    const LIMIT: usize = 255;
    let mut process = |line: &[u8]| {
        if let Some(i) = line.iter().position(|&c| c == b' ') {
            visit(&line[..i], &line[i + 1..])?;
        }
        Ok(())
    };
    // Borrow complete records directly. Only a record split across two
    // BufRead windows needs a copy, and its length is bounded by fgets.
    let mut tail = [0; LIMIT];
    let mut used = 0;
    loop {
        let buf = match input.fill_buf() {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            other => other?,
        };
        if buf.is_empty() {
            return process(&tail[..used]);
        }
        let mut start = 0;
        for newline in memchr::memchr_iter(b'\n', buf).chain(std::iter::once(buf.len())) {
            let end = (newline + 1).min(buf.len());
            let mut part = &buf[start..end];
            start = end;
            if used != 0 {
                let n = part.len().min(LIMIT - used);
                tail[used..used + n].copy_from_slice(&part[..n]);
                used += n;
                part = &part[n..];
                if used == LIMIT || newline < buf.len() {
                    process(&tail[..used])?;
                    used = 0;
                }
            }
            while part.len() >= LIMIT {
                process(&part[..LIMIT])?;
                part = &part[LIMIT..];
            }
            if !part.is_empty() {
                if newline < buf.len() {
                    process(part)?;
                } else {
                    tail[..part.len()].copy_from_slice(part);
                    used = part.len();
                }
            }
        }
        input.consume(start);
    }
}

pub(super) fn stats(input: impl BufRead) -> io::Result<Stats> {
    let mut s = Stats::default();
    records(input, |tag, _| {
        match tag {
            b"vn" => s.normals += 1,
            b"vt" => s.uvs += 1,
            b"v" => s.positions += 1,
            b"f" => s.faces += 1,
            b"o" => s.objects += 1,
            _ => {}
        }
        Ok(())
    })?;
    s.objects = s.objects.max(1);
    // The game and the editor share signed, 32-bit element counts.
    if [
        s.positions * 3,
        s.normals * 3,
        s.uvs * 3,
        s.faces * 6,
        s.objects,
    ]
    .into_iter()
    .any(|n| n > i32::MAX as usize)
    {
        return Err(invalid("OBJ exceeds engine index range"));
    }
    Ok(s)
}

#[derive(Default)]
pub(super) struct Buffers<'a> {
    pub positions: &'a mut [f32],
    pub normals: &'a mut [f32],
    pub uvs: &'a mut [f32],
    pub position_indices: &'a mut [u32],
    pub normal_indices: &'a mut [u32],
    pub uv_indices: &'a mut [u32],
}

#[derive(Debug, Default)]
pub(super) struct Decoded {
    pub triangles: usize,
    pub invalid: [bool; 3],
}

fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

fn words(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes
        .split(u8::is_ascii_whitespace)
        .filter(|s| !s.is_empty())
}

fn coordinates<const N: usize>(dest: &mut [f32], count: usize, row: &[u8]) -> io::Result<()> {
    let values = dest
        .get_mut(count * N..(count + 1) * N)
        .ok_or_else(|| invalid("OBJ attribute count changed"))?;
    for (slot, word) in values.iter_mut().zip(words(row)) {
        let Some(value) = std::str::from_utf8(word)
            .ok()
            .and_then(|s| s.parse::<f32>().ok())
        else {
            break;
        };
        if !value.is_finite() {
            return Err(invalid("non-finite OBJ coordinate"));
        }
        *slot = value;
    }
    Ok(())
}

// Scan a numeric prefix. The exporter occasionally puts a continuation
// backslash directly after the final corner. The first line still describes
// a triangle, including that last normal index.
fn index(input: &mut &[u8], count: usize, bad: &mut bool) -> Option<u32> {
    let bytes = input.trim_ascii_start();
    let bytes = bytes.strip_prefix(b"+").unwrap_or(bytes);
    let mut value = 0u32;
    let mut i = 0;
    while let Some(&c @ b'0'..=b'9') = bytes.get(i) {
        value = value.saturating_mul(10).saturating_add((c - b'0') as u32);
        i += 1;
    }
    if i == 0 {
        return None;
    }
    *input = &bytes[i..];
    let value = value.saturating_sub(1);
    if value as usize >= count {
        *bad = true;
        return Some(0);
    }
    Some(value)
}

fn corners(
    mut row: &[u8],
    stats: Stats,
    bad: &mut [bool; 3],
    second_uv: bool,
) -> ([[u32; 3]; 4], bool) {
    // Only the legacy secondary UV reader uses the missing-index sentinel.
    let missing = if second_uv { u32::MAX } else { 0 };
    let mut result = [[0, missing, 0]; 4];
    let mut complete = 0;
    for corner in &mut result {
        let Some(v) = index(&mut row, stats.positions, &mut bad[0]) else {
            break;
        };
        corner[0] = v;
        if stats.uvs != 0 || stats.normals != 0 {
            let Some(rest) = row.strip_prefix(b"/") else {
                break;
            };
            row = rest;
        }
        if stats.uvs != 0 {
            let Some(t) = index(&mut row, stats.uvs, &mut bad[1]) else {
                break;
            };
            corner[1] = t;
        }
        if stats.normals != 0 {
            let Some(rest) = row.strip_prefix(b"/") else {
                break;
            };
            row = rest;
            let Some(n) = index(&mut row, stats.normals, &mut bad[2]) else {
                break;
            };
            corner[2] = n;
        }
        complete += 1;
    }
    (result, complete == 4)
}
pub(super) fn read(
    input: impl BufRead,
    stats: Stats,
    out: Buffers<'_>,
    second_uv: bool,
) -> io::Result<Decoded> {
    let mut result = Decoded::default();
    let mut seen = Stats::default();
    records(input, |tag, row| {
        match tag {
            b"v" => {
                if !second_uv {
                    coordinates::<3>(out.positions, seen.positions, row)?;
                }
                seen.positions += 1;
            }
            b"vn" => {
                if !second_uv {
                    coordinates::<3>(out.normals, seen.normals, row)?;
                }
                seen.normals += 1;
            }
            b"vt" => {
                coordinates::<2>(out.uvs, seen.uvs, row)?;
                seen.uvs += 1;
            }
            b"f" => {
                let (indices, quad) = corners(row, stats, &mut result.invalid, second_uv);
                let quad = quad && (!second_uv || stats.uvs > 0);
                let base = result.triangles * 3;
                let count = if quad { 6 } else { 3 };
                let end = base + count;
                if end > out.uv_indices.len()
                    || (!second_uv
                        && (end > out.position_indices.len() || end > out.normal_indices.len()))
                {
                    return Err(invalid("OBJ face count changed"));
                }
                for (i, &corner) in [0, 1, 2, 3, 0, 2][..count].iter().enumerate() {
                    let [p, t, n] = indices[corner];
                    out.uv_indices[base + i] = t;
                    if !second_uv {
                        out.position_indices[base + i] = p;
                        out.normal_indices[base + i] = n;
                    }
                }
                result.triangles += count / 3;
                seen.faces += 1;
            }
            b"o" => seen.objects += 1,
            _ => {}
        }
        Ok(())
    })?;
    seen.objects = seen.objects.max(1);
    if seen != stats {
        return Err(invalid("OBJ changed between scan and decode"));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn record_boundaries_match_fgets_even_when_a_long_line_spans_buffers() {
        let mut file = b"o start\nv 1 2 3\n\n".to_vec();
        for n in [1, 2, 254, 255, 256, 509, 510, 512, 2048] {
            file.extend_from_slice(b"# ");
            file.extend(std::iter::repeat_n(0xff, n));
            file.extend_from_slice(b" f 1/2/3\r\nvt 0.5 0.5\n");
        }
        file.extend_from_slice(b"v 8 9 10");
        let expected = file
            .split_inclusive(|&c| c == b'\n')
            .flat_map(|line| line.chunks(255))
            .filter_map(|row| {
                let i = row.iter().position(|&c| c == b' ')?;
                Some((row[..i].to_vec(), row[i + 1..].to_vec()))
            })
            .collect::<Vec<_>>();
        for size in [1, 2, 7, 254, 255, 256, 8192, file.len()] {
            let mut result = Vec::new();
            records(BufReader::with_capacity(size, &file[..]), |tag, row| {
                result.push((tag.to_vec(), row.to_vec()));
                Ok(())
            })
            .unwrap();
            assert_eq!(result, expected, "capacity {size}");
        }
    }

    #[test]
    fn corners_and_attributes_remain_in_authored_order() {
        let data = b"# \xff\r\nv 1.0 -0.0 0\nv 2 0 0\nv 3 0 0\nv 4 0 0\n\
          vn 0 1 0\nvn 0 0 -1\nvt 0.25 1.0 5\nvt 3.75e-3 -1\n\
          f 1/2/2 2/1/1 3/1/2 4/2/1\nf 3/1/2 1/2/1 4/2/2\\\r\n";
        let counts = stats(BufReader::with_capacity(3, &data[..])).unwrap();
        assert_eq!(
            counts,
            Stats {
                positions: 4,
                normals: 2,
                uvs: 2,
                faces: 2,
                objects: 1
            }
        );
        let mut v = [0.; 12];
        let mut n = [0.; 6];
        let mut t = [0.; 4];
        let mut vi = [0; 12];
        let mut ti = vi;
        let mut ni = vi;
        let result = read(
            &data[..],
            counts,
            Buffers {
                positions: &mut v,
                normals: &mut n,
                uvs: &mut t,
                position_indices: &mut vi,
                normal_indices: &mut ni,
                uv_indices: &mut ti,
            },
            false,
        )
        .unwrap();
        assert_eq!(result.triangles, 3);
        assert_eq!(result.invalid, [false; 3]);
        assert_eq!(v[1].to_bits(), (-0.0f32).to_bits());
        assert_eq!(&n[3..], &[0., 0., -1.]);
        assert_eq!(t, [0.25, 1., 0.00375, -1.]);
        assert_eq!(&vi[..9], &[0, 1, 2, 3, 0, 2, 2, 0, 3]);
        assert_eq!(&ti[..9], &[1, 0, 0, 1, 1, 0, 0, 1, 1]);
        assert_eq!(&ni[..9], &[1, 0, 1, 0, 1, 1, 1, 0, 1]);
    }

    #[test]
    fn missing_texture_fields_and_separate_uv_indices() {
        let mut invalid = [false; 3];
        let mut counts = Stats {
            positions: 3,
            normals: 3,
            ..Stats::default()
        };
        let (indices, quad) = corners(b"3//2 1//3 2//1", counts, &mut invalid, false);
        assert_eq!(indices[0], [2, 0, 1]);
        assert!(!quad);
        counts.normals = 0;
        counts.uvs = 3;
        let (indices, _) = corners(b"1/2 3/1 2/3", counts, &mut invalid, true);
        assert_eq!(indices[2], [1, 2, 0]);
        assert_eq!(invalid, [false; 3]);
    }

    #[test]
    fn invalid_or_replaced_mesh_cannot_write_past_a_counted_buffer() {
        let mut invalid = [false; 3];
        let counts = Stats {
            positions: 2,
            objects: 1,
            ..Stats::default()
        };
        let (indices, _) = corners(b"1 2 3", counts, &mut invalid, false);
        assert_eq!(indices[2][0], 0);
        assert_eq!(invalid, [true, false, false]);
        let mut values = [0.; 6];
        for data in [
            b"v nan 0 0\nv 1 2 3\n".as_slice(),
            b"v 0 1 2\nv 0 1 2\nv 3 4 5\n",
            b"v 1 2 3\n",
            b"v 1 2 3\nv 0 1 2\nf 1 1 2\n",
        ] {
            assert!(
                read(
                    data,
                    counts,
                    Buffers {
                        positions: &mut values,
                        ..Default::default()
                    },
                    false
                )
                .is_err()
            );
        }
    }
}
