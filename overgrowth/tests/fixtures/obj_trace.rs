// Same Rust module as the live mesh and collision reader.
#[path = "../../game/src/graphics/obj.rs"]
mod obj;
use obj::{Buffers, Stats};
use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn compare_mesh(
    name: *const i8,
    counts: *const [i32; 5],
    triangles: u32,
    buffers: *const [*const u32; 8],
) -> usize {
    let name = Path::new(OsStr::from_bytes(
        unsafe { CStr::from_ptr(name) }.to_bytes(),
    ));
    let bytes = std::fs::read(name).unwrap();
    let stats = obj::stats(&bytes[..]).unwrap();
    let Stats {
        positions,
        normals,
        uvs,
        faces,
        objects,
    } = stats;
    assert_eq!(
        [positions, normals, uvs, faces, objects],
        unsafe { *counts }.map(|n| n as usize),
        "{name:?}"
    );
    let mut v = vec![0.; positions * 3];
    let mut n = vec![0.; normals * 3];
    let mut t = vec![0.; uvs * 2];
    let mut vi = vec![0; faces * 6];
    let mut ni = vi.clone();
    let mut ti = vi.clone();
    let out = Buffers {
        positions: &mut v,
        normals: &mut n,
        uvs: &mut t,
        position_indices: &mut vi,
        normal_indices: &mut ni,
        uv_indices: &mut ti,
    };
    let read = obj::read(&bytes[..], stats, out, false).unwrap_or_else(|e| panic!("{name:?}: {e}"));
    assert_eq!(read.triangles, triangles as usize, "{name:?}");
    let mut total = 0;
    let mut compare = |i: usize, actual: &[u32]| {
        if actual.is_empty() {
            return;
        }
        let old = unsafe { std::slice::from_raw_parts((*buffers)[i], actual.len()) };
        if let Some(at) = old.iter().zip(actual).position(|(a, b)| a != b) {
            panic!(
                "{name:?} buffer {i} index {at} native {:#x} rust {:#x}",
                old[at], actual[at]
            );
        }
        total += old.len();
    };
    let bits = |v: Vec<f32>| v.into_iter().map(f32::to_bits).collect::<Vec<_>>();
    compare(0, &bits(v));
    compare(1, &bits(n));
    compare(2, &bits(t));
    compare(3, &vi);
    compare(4, &ni);
    compare(5, &ti);
    if uvs > 0 {
        let mut t = vec![0.; uvs * 2];
        let mut ti = vec![0; faces * 6];
        let out = Buffers {
            uvs: &mut t,
            uv_indices: &mut ti,
            ..Default::default()
        };
        obj::read(&bytes[..], stats, out, true).unwrap();
        compare(6, &bits(t));
        compare(7, &ti);
    }
    total
}
