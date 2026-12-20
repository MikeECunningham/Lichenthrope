//! Detour archive test bridge. Runtime code calls the same codec directly.
#[path = "../src/ai/tilemesh/tiles.rs"]
#[allow(dead_code)]
mod tiles;
use std::{ffi::c_void, slice};
use tiles::{Archive, Parameters, Tile, parse};
type Context = *mut c_void;
type Init = extern "C" fn(*const Parameters) -> Context;
type Load = extern "C" fn(Context, u32, *const u8, i32) -> bool;
type Release = extern "C" fn(Context);
type Lookup = extern "C" fn(*const c_void, i32, *mut u32, *mut i32) -> *const u8;
type Put = extern "C" fn(Context, *const u8, usize) -> bool;

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_tiles_read(
    ptr: *const u8,
    len: usize,
    init: Init,
    load: Load,
    release: Release,
) -> Context {
    let null = std::ptr::null_mut();
    if ptr.is_null() || len == 0 {
        return null;
    }
    let Some(archive) = parse(unsafe { slice::from_raw_parts(ptr, len) }) else {
        return null;
    };
    let mesh = init(archive.params);
    if mesh.is_null() {
        return null;
    }
    for tile in archive.tiles {
        if !load(mesh, tile.id, tile.data.as_ptr(), tile.data.len() as i32) {
            release(mesh);
            return null;
        }
    }
    mesh
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_tiles_write(
    mesh: *const c_void,
    params: &Parameters,
    n: i32,
    get: Lookup,
    file: Context,
    put: Put,
) -> bool {
    let mut tiles = vec![];
    for i in 0..n {
        let (mut id, mut len) = (0, 0);
        let data = get(mesh, i, &mut id, &mut len);
        if data.is_null() || len == 0 {
            continue;
        }
        if id == 0 || len < 0 {
            return false;
        }
        tiles.push(Tile {
            id,
            data: unsafe { slice::from_raw_parts(data, len as usize) },
        });
    }
    Archive { params, tiles }.write(|part| put(file, part.as_ptr(), part.len()))
}
