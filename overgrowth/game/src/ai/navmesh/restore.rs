use super::*;
use crate::ai::tilemesh::{serialize, tiles};

struct Level(Ptr);
impl Level {
    fn new() -> Self {
        Self(unsafe { new_nav_mesh() })
    }
    fn load(&mut self, bytes: &[u8]) -> bool {
        unsafe { accept(self.0, bytes) }
    }
    fn save(&self) -> Vec<u8> {
        unsafe {
            assert!(loaded_tiles(self.0).is_some_and(|mesh| !mesh.is_null()));
            serialize(self.0.add(NAV_MESH_SAMPLE_TILE_MESH)).unwrap()
        }
    }
}
impl Drop for Level {
    fn drop(&mut self) {
        unsafe { delete_nav_mesh(self.0) }
    }
}

// One triangular floor, with an optional second entry at the same grid
// coordinate. The latter only fails after the first tile has been linked.
fn archive(duplicate: bool) -> Vec<u8> {
    let params = bytemuck::cast([0u32, 0, 0, 4f32.to_bits(), 4f32.to_bits(), 2, 1]);
    let n = if duplicate { 2 } else { 1 };
    let mut bytes = tiles::header(&params, n).to_vec();
    let mut data = vec![0u8; tiles::HEADER + 3 * 12 + 32 + 3 * 12 + 12];
    let header = [u32::from_be_bytes(*b"DNAV"), 7, 0, 0, 0, 0, 1, 3, 3, 1];
    data[..40].copy_from_slice(bytemuck::bytes_of(&header));
    data[100..136].copy_from_slice(bytemuck::bytes_of(&[0f32, 0., 0., 0., 0., 1., 1., 0., 0.]));
    data[140..146].copy_from_slice(bytemuck::bytes_of(&[0u16, 1, 2]));
    data[164] = 1;
    data[166] = 3;
    for slot in 0..n {
        bytes.extend_from_slice(&(2 + slot).to_le_bytes());
        bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&data);
    }
    bytes
}

#[test]
fn a_partial_tile_load_never_discards_the_active_mesh_or_query() {
    let mut level = Level::new();
    let good = archive(false);
    let bad = archive(true);
    assert!(!level.load(&bad));
    assert!(unsafe { loaded_tiles(level.0) }.is_none());
    assert!(level.load(&good));
    let saved = level.save();
    for _ in 0..3 {
        let before = unsafe { loaded_tiles(level.0) };
        assert!(!level.load(&bad));
        assert_eq!(unsafe { loaded_tiles(level.0) }, before);
        assert_eq!(saved, level.save());
        assert!(level.load(&saved));
    }
    unsafe {
        let tile = level.0.add(NAV_MESH_SAMPLE_TILE_MESH);
        let query = ffi::tile_mesh_get_nav_mesh_query(tile);
        assert_eq!(crate::navigation::query_capacity(query), 2048);
        ffi::tile_mesh_handle_mesh_changed(tile, level.0.add(NAV_MESH_GEOM));
        assert_eq!(crate::navigation::query_capacity(query), 0);
        assert!(ffi::tile_mesh_get_nav_mesh(tile).is_null());
        assert!(level.load(&saved));
        assert_eq!(ffi::tile_mesh_get_nav_mesh_query(tile), query);
        assert_eq!(crate::navigation::query_capacity(query), 2048);
    }
}

#[test]
#[ignore = "run through overgrowth/native/nav_tiles_check.py --client"]
fn installed_archives_match_the_native_mesh_writer() {
    use std::io::{BufReader, Read};
    let mut file =
        BufReader::new(std::fs::File::open(std::env::var_os("LICH_NAV_CASES").unwrap()).unwrap());
    let mut level = Level::new();
    let mut count = 0;
    let mut fallback = 0;
    loop {
        let mut sizes = [0u32; 2];
        file.read_exact(bytemuck::bytes_of_mut(&mut sizes)).unwrap();
        if sizes == [0, 0] {
            break;
        }
        let mut input = vec![0u8; sizes[0] as usize];
        let mut expected = vec![0u8; sizes[1] as usize];
        file.read_exact(&mut input).unwrap();
        file.read_exact(&mut expected).unwrap();
        count += 1;
        if expected.is_empty() {
            let before = unsafe { loaded_tiles(level.0) };
            assert!(
                !level.load(&input),
                "overlapping polygon IDs in archive {count}"
            );
            assert_eq!(before, unsafe { loaded_tiles(level.0) });
            fallback += 1;
            continue;
        }
        assert!(level.load(&input), "loading archive {count}");
        let actual = level.save();
        assert_eq!(actual.len(), expected.len(), "size of archive {count}");
        assert!(actual == expected, "rewriting archive {count}");
    }
    assert!(count > fallback);
    eprintln!(
        "{} archives matched in the game loader, {fallback} rejected for overlapping polygon IDs",
        count - fallback
    );
}
