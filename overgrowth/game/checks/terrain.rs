//! Link the same terrain reducer and OBJ exporter as the playable client.
// This isolated rustc fixture has no Bevy runtime. Exercise the production
// reducer with the same disjoint and short-tail slices used by the game.
mod job {
    pub fn chunks<T: Send>(items: &mut [T], size: usize, run: impl Fn(&mut [T]) + Sync) {
        if std::env::var_os("TERRAIN_WORKERS").is_none() || items.len() <= size {
            return items.chunks_mut(size).for_each(run);
        }
        let group = items.len().div_ceil(size).div_ceil(4) * size;
        std::thread::scope(|scope| {
            for batch in items.chunks_mut(group) {
                scope.spawn(|| batch.chunks_mut(size).for_each(&run));
            }
        });
    }
}
#[path = "../src/graphics/models/simplify.rs"]
mod simplify;
use std::io::BufWriter;
#[unsafe(no_mangle)]
unsafe extern "C" fn reduce(
    points: *const [f32; 3],
    np: usize,
    faces: *const [u32; 3],
    nf: usize,
    target: i32,
    positions: *mut [f64; 3],
    indices: *mut [u32; 3],
    counts: *mut usize,
) {
    unsafe {
        let mesh = simplify::simplify(
            std::slice::from_raw_parts(points, np),
            std::slice::from_raw_parts(faces, nf),
            target,
        )
        .unwrap();
        counts.write(mesh.points.len());
        counts.add(1).write(mesh.faces.len());
        std::ptr::copy_nonoverlapping(mesh.points.as_ptr(), positions, mesh.points.len());
        std::ptr::copy_nonoverlapping(mesh.faces.as_ptr(), indices, mesh.faces.len());
        mesh.write_obj(&mut BufWriter::new(
            std::fs::File::create("port.obj").unwrap(),
        ))
        .unwrap();
    }
}
