//! Overgrowth tiled navigation (Source/AI/tilemesh.cpp, Apache-2.0).
//! The archive and the loose .nav path use the same MSET v1 stream.
//! Header, reference order and payload are preserved verbatim on save.

pub(super) type Parameters = [u8; 28];
type V = [f32; 3];
const MAGIC: u32 = u32::from_be_bytes(*b"MSET");
const TILE_MAGIC: u32 = u32::from_be_bytes(*b"DNAV");
pub const HEADER: usize = 100;

pub fn word(bytes: &[u8], index: usize) -> u32 {
    let offset = 4 * index;
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}
pub(super) struct Tile<'a> {
    pub(super) id: u32,
    pub(super) data: &'a [u8],
}
pub(super) struct Archive<'a> {
    pub(super) params: &'a Parameters,
    pub(super) tiles: Vec<Tile<'a>>,
}

pub fn valid_tile(bytes: &[u8]) -> bool {
    if bytes.len() < HEADER || word(bytes, 0) != TILE_MAGIC || word(bytes, 1) != 7 {
        return false;
    }
    // Poly, vertex, link, detail, detail vertex, detail triangle, BV node,
    // off-mesh connection. The adapter checks these sizes against Detour.
    let widths = [32u64, 12, 12, 12, 12, 4, 16, 36];
    let size = widths
        .iter()
        .enumerate()
        .fold(HEADER as u64, |n, (i, width)| {
            n + *width * word(bytes, i + 6) as u64
        });
    size == bytes.len() as u64
}

pub(super) fn parse(data: &[u8]) -> Option<Archive<'_>> {
    let (header, mut rest) = data.split_at_checked(40)?;
    if word(header, 0) != MAGIC || word(header, 1) != 1 {
        return None;
    }
    let count = word(header, 2) as usize;
    let params: &Parameters = header[12..].try_into().ok()?;
    let tile_cap = word(params, 5);
    let polys = word(params, 6);
    if tile_cap == 0
        || polys == 0
        || tile_cap > 1 << 22
        || polys > 1 << 22
        || tile_cap.next_power_of_two() as u64 * polys.next_power_of_two() as u64 > 1 << 22
        || count > tile_cap as usize
        || count > rest.len() / 8
    {
        return None;
    }
    let mut tiles = Vec::with_capacity(count);
    for _ in 0..count {
        let (h, payload) = rest.split_at_checked(8)?;
        let (id, len) = (word(h, 0), word(h, 1));
        if id == 0 || len == 0 {
            break;
        }
        if len > i32::MAX as u32 {
            return None;
        }
        let (data, tail) = payload.split_at_checked(len as usize)?;
        if !valid_tile(data) {
            return None;
        }
        tiles.push(Tile { id, data });
        rest = tail;
    }
    Some(Archive { params, tiles })
}

pub(crate) fn header(params: &Parameters, count: u32) -> [u8; 40] {
    let mut head = [0u8; 40];
    head[..4].copy_from_slice(&MAGIC.to_le_bytes());
    head[4..8].copy_from_slice(&1u32.to_le_bytes());
    head[8..12].copy_from_slice(&count.to_le_bytes());
    head[12..].copy_from_slice(params);
    head
}

#[cfg(any(test, not(lich_client)))]
impl Archive<'_> {
    pub(super) fn write(&self, mut put: impl FnMut(&[u8]) -> bool) -> bool {
        let head = header(self.params, self.tiles.len() as u32);
        if !put(&head) {
            return false;
        }
        for tile in &self.tiles {
            let mut h = [0u8; 8];
            h[..4].copy_from_slice(&tile.id.to_le_bytes());
            h[4..].copy_from_slice(&(tile.data.len() as u32).to_le_bytes());
            if !put(&h) || !put(tile.data) {
                return false;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Grid {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) max_tiles: i32,
    pub(super) max_polys: i32,
}

pub(super) fn grid(lo: &V, hi: &V, cell: f32, size: f32) -> Grid {
    let cells = (size as i32).max(1) as u32;
    let [width, height] = [0, 2].map(|i| {
        let voxels = ((hi[i] - lo[i]) / cell + 0.5) as u32;
        voxels.div_ceil(cells).min(i32::MAX as u32)
    });
    // A Detour ID reserves 10 bits for the salt. Split the remaining
    // 22 between tile and polygon, with up to 14 bits for the tile.
    let max_tiles = width
        .saturating_mul(height)
        .min(1 << 14)
        .next_power_of_two() as i32;
    Grid {
        width: width as i32,
        height: height as i32,
        max_tiles,
        max_polys: (1 << 22) / max_tiles,
    }
}

pub(super) fn bounds(lo: &V, hi: &V, size: f32, x: i32, y: i32) -> [V; 2] {
    let corner =
        |x: i32, y: i32, height: f32| [lo[0] + x as f32 * size, height, lo[2] + y as f32 * size];
    [corner(x, y, lo[1]), corner(x + 1, y + 1, hi[1])]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_preserves_native_cell_rounding() {
        let g = grid(&[0.; 3], &[128.49, 90., 128.5], 1., 128.);
        assert_eq!((g.width, g.height), (1, 2));
        assert_eq!((g.max_tiles, g.max_polys), (2, 1 << 21));
        let g = grid(&[0.; 3], &[50000.; 3], 1., 1.);
        assert_eq!((g.max_tiles, g.max_polys), (1 << 14, 256));
    }
    #[test]
    fn rejects_incomplete_or_inconsistent_tiles_before_publication() {
        let mut params = [0; 28];
        params[20] = 2;
        params[24] = 128;
        let mut body = [0; HEADER + 32];
        body[0..4].copy_from_slice(&TILE_MAGIC.to_le_bytes());
        body[4] = 7;
        body[24] = 1;
        let archive = Archive {
            params: &params,
            tiles: vec![Tile {
                id: 512,
                data: &body,
            }],
        };
        let mut bytes = vec![];
        assert!(archive.write(|chunk| {
            bytes.extend_from_slice(chunk);
            true
        }));
        assert_eq!(parse(&bytes).unwrap().tiles[0].data, &body);
        for n in 0..bytes.len() {
            assert!(parse(&bytes[..n]).is_none());
        }
        bytes[48 + 24] = 2;
        assert!(parse(&bytes).is_none());
    }
}
