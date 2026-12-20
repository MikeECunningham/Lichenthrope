//! Link the same terrain reducer and OBJ exporter as the playable client.
type Ptr = *mut std::ffi::c_void;
#[allow(dead_code)]
#[path = "../src/job.rs"]
mod job;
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
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            if std::env::var_os("TERRAIN_WORKERS").is_some() {
                job::install(
                    |n, run| {
                        std::thread::scope(|scope| {
                            for worker in 0..4 {
                                scope.spawn(move || {
                                    for i in (0..n).rev().skip(worker).step_by(4) {
                                        run(i);
                                    }
                                });
                            }
                        });
                    },
                    || Box::new(|| ()),
                );
            }
        });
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
