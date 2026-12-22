// SPDX-License-Identifier: MIT
//! See FQMS-LICENSE.txt. The ordered simplifier is shared with the map
//! generator, which also needs to pin vertices around stream beds.
pub(super) use crate::generated::simplify::Mesh;
use crate::generated::simplify::{Parallel, reduce};
use std::io::{self, Write};

struct Jobs;
impl Parallel for Jobs {
    fn chunks<T: Send>(items: &mut [T], size: usize, run: impl Fn(&mut [T]) + Sync) {
        crate::job::chunks(items, size, run);
    }
}

pub(super) fn simplify(
    points: &[[f32; 3]],
    faces: &[[u32; 3]],
    target: i32,
) -> Result<Mesh, &'static str> {
    reduce::<Jobs>(
        points.iter().map(|p| (p.map(f64::from), false)),
        faces.iter().copied(),
        target.max(0) as usize,
    )
}

// The game reloads this OBJ immediately. Its six significant digits are
// observable by collision, pathfinding, terrain caches and future replays.
impl Mesh {
    pub(super) fn write_obj(&self, out: &mut impl Write) -> io::Result<()> {
        unsafe extern "C" {
            fn snprintf(buf: *mut u8, n: u64, format: *mut u8, ...) -> i32;
        }
        let mut line = [0u8; 128];
        for &[x, y, z] in &self.points {
            let n = unsafe {
                snprintf(
                    line.as_mut_ptr(),
                    line.len() as u64,
                    c"v %g %g %g\n".as_ptr().cast_mut().cast(),
                    x,
                    y,
                    z,
                )
            };
            if n < 0 || n as usize >= line.len() {
                return Err(io::Error::other("terrain vertex formatting failed"));
            }
            out.write_all(&line[..n as usize])?;
        }
        for &[a, b, c] in &self.faces {
            writeln!(out, "f {} {} {}", a + 1, b + 1, c + 1)?;
        }
        out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_reduction_still_compacts_and_rounds_in_source_order() {
        let points = [
            [0.0, 0., 0.],
            [1.0, 1., -0.],
            [7., 1., 3.],
            [1.234567, 0., 0.],
            [0., 1., 0.],
        ];
        let mesh = simplify(&points, &[[4, 1, 3]], 2).unwrap();
        let mut out = Vec::new();
        mesh.write_obj(&mut out).unwrap();
        assert_eq!(out, b"v 1 1 -0\nv 1.23457 0 0\nv 0 1 0\nf 3 1 2\n");
        assert!(simplify(&points, &[[4, 1, 5]], 1).is_err());
        assert!(simplify(&points, &[], 0).unwrap().points.is_empty());
    }
}
