//! Engine adapter for the Wavefront reader. Resolve files through the game
//! so campaign and mod search paths retain their precedence. Reserve all
//! vectors in the owning model before lending out any slices.
use super::obj::{Buffers, Stats};
use super::*;
use lichenthrope_storage::OsStrExt;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufReader};

unsafe fn open(name: Ptr, sources: u32, required: bool) -> io::Result<BufReader<File>> {
    let mut absolute = [0u8; 2048];
    unsafe {
        ffi::find_file_path(
            view::characters(name).first,
            absolute.as_mut_ptr(),
            absolute.len() as i32,
            sources as i32,
            required,
        );
    }
    let end = absolute
        .iter()
        .position(|&c| c == 0)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "unterminated model path"))?;
    File::open(OsStr::from_bytes(&absolute[..end])).map(BufReader::new)
}

unsafe fn store_stats(dst: Ptr, stats: Stats) {
    for (offset, value) in [
        (OBJ_FILE_STATS_NUM_NORMAL, stats.normals),
        (OBJ_FILE_STATS_NUM_TEX, stats.uvs),
        (OBJ_FILE_STATS_NUM_VERT, stats.positions),
        (OBJ_FILE_STATS_NUM_FACE, stats.faces),
        (OBJ_FILE_STATS_OBJECTS, stats.objects),
    ] {
        unsafe { dst.add(offset).cast::<i32>().write(value as i32) }
    }
}

unsafe fn load_stats(src: Ptr) -> Stats {
    let count = |offset| unsafe { src.add(offset).cast::<i32>().read().max(0) as usize };
    Stats {
        positions: count(OBJ_FILE_STATS_NUM_VERT),
        normals: count(OBJ_FILE_STATS_NUM_NORMAL),
        uvs: count(OBJ_FILE_STATS_NUM_TEX),
        faces: count(OBJ_FILE_STATS_NUM_FACE),
        objects: count(OBJ_FILE_STATS_OBJECTS),
    }
}

pub(super) unsafe fn scan(name: Ptr, dst: Ptr, required: bool) -> bool {
    unsafe {
        match open(name, K_ANY_PATH, required).and_then(obj::stats) {
            Ok(stats) => {
                store_stats(dst, stats);
                true
            }
            Err(_) => {
                store_stats(dst, Stats::default());
                if required {
                    ffi::fatal_error(
                        c_text(c"Error"),
                        c_text(c"Could not open OBJ file \"%s\""),
                        view::characters(name).first,
                    );
                }
                false
            }
        }
    }
}

unsafe fn reserve(dst: Ptr, stats: Stats, second: bool) {
    unsafe {
        let tex = (stats.uvs * 2) as u64;
        let indices = (stats.faces * 6) as u64;
        if second {
            ffi::vector_resize_2(dst.add(TEMP_MODEL_TEX_COORDS2), tex);
            ffi::vector_resize_4(dst.add(TEMP_MODEL_TEX_INDICES2), indices);
            return;
        }
        for (offset, count) in [
            (TEMP_MODEL_VERTICES, stats.positions * 3),
            (TEMP_MODEL_NORMALS, stats.normals * 3),
            (TEMP_MODEL_TANGENTS, stats.uvs * 3),
            (TEMP_MODEL_BITANGENTS, stats.uvs * 3),
            (TEMP_MODEL_TEX_COORDS, stats.uvs * 2),
            (TEMP_MODEL_TEX_COORDS2, 0),
        ] {
            ffi::vector_resize_2(dst.add(offset), count as u64);
        }
        for offset in [
            TEMP_MODEL_VERT_INDICES,
            TEMP_MODEL_TEX_INDICES,
            TEMP_MODEL_NORM_INDICES,
        ] {
            ffi::vector_resize_4(dst.add(offset), indices);
        }
        for offset in [TEMP_MODEL_VC, TEMP_MODEL_NC, TEMP_MODEL_TC, TEMP_MODEL_FC] {
            dst.add(offset).cast::<u32>().write(0);
        }
    }
}

// Each member is a distinct vector. The caller keeps the TempModel pinned
// and exclusively borrowed through the end of obj::read.
unsafe fn buffers<'a>(dst: Ptr, second: bool) -> Buffers<'a> {
    unsafe {
        let v = |offset| view::elements::<4>(dst.add(offset));
        if second {
            return Buffers {
                uvs: v(TEMP_MODEL_TEX_COORDS2).write_slice(),
                uv_indices: v(TEMP_MODEL_TEX_INDICES2).write_slice(),
                ..Default::default()
            };
        }
        Buffers {
            positions: v(TEMP_MODEL_VERTICES).write_slice(),
            normals: v(TEMP_MODEL_NORMALS).write_slice(),
            uvs: v(TEMP_MODEL_TEX_COORDS).write_slice(),
            position_indices: v(TEMP_MODEL_VERT_INDICES).write_slice(),
            normal_indices: v(TEMP_MODEL_NORM_INDICES).write_slice(),
            uv_indices: v(TEMP_MODEL_TEX_INDICES).write_slice(),
        }
    }
}

unsafe fn report_index(name: Ptr, suffix: &std::ffi::CStr) {
    unsafe {
        crate::logging::Line::new(ERROR, b"__", b"obj_reader.rs", line!() as i32)
            .bytes(b"Error when loading: ")
            .text(name)
            .bytes(suffix.to_bytes())
            .newline();
    }
}

pub(super) unsafe fn load(name: Ptr, dst: Ptr, counts: Ptr, second: bool) {
    unsafe {
        let sources = if second {
            K_DATA_PATHS | K_MOD_PATHS
        } else {
            K_ANY_PATH
        };
        let stats = load_stats(counts);
        reserve(dst, stats, second);
        let data = open(name, sources, true)
            .and_then(|file| obj::read(file, stats, buffers(dst, second), second));
        let Ok(result) = data else {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not read OBJ file \"%s\""),
                view::characters(name).first,
            );
            return;
        };
        if second {
            return;
        }
        for (offset, count) in [
            (TEMP_MODEL_VC, stats.positions),
            (TEMP_MODEL_NC, stats.normals),
            (TEMP_MODEL_TC, stats.uvs),
            (TEMP_MODEL_FC, result.triangles),
        ] {
            dst.add(offset).cast::<u32>().write(count as u32);
        }
        check_indices(name, &result);
    }
}

unsafe fn check_indices(name: Ptr, result: &obj::Decoded) {
    unsafe {
        for (bad, label) in result.invalid.into_iter().zip([
            c" face (v) indices exceed the position count.",
            c" face (vt) indices exceed the texture coordinate count.",
            c" face (vn) indices exceed the normal count.",
        ]) {
            if bad {
                report_index(name, label);
            }
        }
    }
}

// All uncached morphs of one rig use the same *unwelded* base face order.
// A batch ends before the next rig is loaded. Never retain paths, pointers
// or geometry across a reload, a change of mods, or a scene transition.
#[derive(Default)]
pub(crate) struct MorphBase {
    pub(crate) files: crate::internal::filesystem::SiblingFiles,
    original: Option<Surface>,
    delta: Surface,
    order: Vec<usize>,
}

#[derive(Default)]
struct Surface {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
}

fn expand<const N: usize>(src: &[f32], indices: &[u32]) -> io::Result<Vec<[f32; N]>> {
    let (values, _) = src.as_chunks::<N>();
    indices
        .iter()
        .map(|&index| {
            values.get(index as usize).copied().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "missing morph attribute")
            })
        })
        .collect()
}

impl Surface {
    unsafe fn load(name: Ptr) -> io::Result<Self> {
        use std::io::Seek;
        unsafe {
            let mut file = open(name, K_ANY_PATH, true)?;
            let stats = obj::stats(&mut file)?;
            file.rewind()?;
            let storage = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_temp_model)));
            let temp = storage.create(|dst| ffi::init_temp_model(dst));
            reserve(temp, stats, false);
            let data = buffers(temp, false);
            let result = obj::read(
                file,
                stats,
                Buffers {
                    positions: data.positions,
                    normals: data.normals,
                    uvs: data.uvs,
                    position_indices: data.position_indices,
                    normal_indices: data.normal_indices,
                    uv_indices: data.uv_indices,
                },
                false,
            )?;
            check_indices(name, &result);
            let n = result.triangles * 3;
            Ok(Self {
                positions: expand(data.positions, &data.position_indices[..n])?,
                uvs: if data.uvs.is_empty() {
                    vec![[0.; 2]; n]
                } else {
                    expand(data.uvs, &data.uv_indices[..n])?
                },
            })
        }
    }
}

fn subtract<const N: usize>(out: &mut [f32], target: &[[f32; N]], base: &[[f32; N]]) {
    for ((dst, current), start) in out.chunks_exact_mut(N).zip(target).zip(base) {
        for i in 0..N {
            dst[i] = current[i] - start[i];
        }
    }
}

// MCache v3 is stored in face order. Never size a buffer from a cache
// header. A truncated file or a different topology needs a fresh read.
impl Surface {
    fn read_cache(
        &mut self,
        mut file: impl io::Read,
        checksum: u16,
        count: usize,
    ) -> io::Result<()> {
        let mut header = [0u8; 8];
        file.read_exact(&mut header)?;
        if header != cache_header(checksum, count) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "stale morph cache",
            ));
        }
        self.positions.resize(count, [0.; 3]);
        self.uvs.resize(count, [0.; 2]);
        file.read_exact(bytemuck::cast_slice_mut(&mut self.positions))?;
        file.read_exact(bytemuck::cast_slice_mut(&mut self.uvs))
    }

    fn write_cache(&self, mut file: impl io::Write, checksum: u16) -> io::Result<()> {
        file.write_all(&cache_header(checksum, self.positions.len()))?;
        file.write_all(bytemuck::cast_slice(&self.positions))?;
        file.write_all(bytemuck::cast_slice(&self.uvs))
    }
}

fn cache_header(checksum: u16, count: usize) -> [u8; 8] {
    let [a, b] = checksum.to_ne_bytes();
    let [c, d] = 3u16.to_ne_bytes();
    let [x, y, z, w] = (count as u32).to_ne_bytes();
    [a, b, c, d, x, y, z, w]
}

fn morph_order(collapse: &[i32], optimize: &[i32], corners: usize) -> io::Result<Vec<usize>> {
    optimize
        .iter()
        .map(|&vertex| {
            collapse
                .get(vertex as usize)
                .map(|&i| i as usize)
                .filter(|&i| i < corners)
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "invalid morph vertex order")
                })
        })
        .collect()
}

impl MorphBase {
    pub(super) unsafe fn load(
        &mut self,
        model: Ptr,
        source: Ptr,
        base: Ptr,
        name: Ptr,
        path: &OsStr,
        checksum: u16,
    ) -> io::Result<()> {
        unsafe {
            let count = source
                .add(MODEL_PRECOLLAPSE_NUM_VERTICES)
                .cast::<i32>()
                .read();
            if count <= 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing base mesh",
                ));
            }
            let n = count as usize;
            if self.order.is_empty() {
                self.order = morph_order(
                    view::elements::<4>(source.add(MODEL_PRECOLLAPSE_VERT_REORDER)).read_slice(),
                    view::elements::<4>(source.add(MODEL_OPTIMIZE_VERT_REORDER)).read_slice(),
                    n,
                )?;
            }
            let delta = &mut self.delta;
            if File::open(path)
                .and_then(|f| delta.read_cache(f, checksum, n))
                .is_err()
            {
                let original = match &self.original {
                    Some(original) => original,
                    None => self.original.insert(Surface::load(base)?),
                };
                let target = Surface::load(name)?;
                if original.positions.len() != n || target.positions.len() < n {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "morph topology differs from base model",
                    ));
                }
                delta.positions.resize(n, [0.; 3]);
                delta.uvs.resize(n, [0.; 2]);
                subtract(
                    delta.positions.as_flattened_mut(),
                    &target.positions,
                    &original.positions,
                );
                subtract(delta.uvs.as_flattened_mut(), &target.uvs, &original.uvs);
                // The cache is optional, as on a read-only install.
                let _ = File::create(path).and_then(|f| delta.write_cache(f, checksum));
            }
            // Gather positions and texture coordinates directly into the final
            // vertex order.
            resize_expression(model, self.order.len());
            let positions = view::elements::<4>(model.add(MODEL_VERTICES)).write_slice::<f32>();
            let uvs = view::elements::<4>(model.add(MODEL_TEX_COORDS)).write_slice::<f32>();
            for ((p, uv), &i) in positions
                .as_chunks_mut::<3>()
                .0
                .iter_mut()
                .zip(uvs.as_chunks_mut::<2>().0)
                .zip(&self.order)
            {
                *p = delta.positions[i];
                *uv = delta.uvs[i];
            }
            Ok(())
        }
    }
}

#[test]
fn morph_order_gathers_both_permutations_and_rejects_bad_indices() {
    assert_eq!(morph_order(&[3, 1, 0], &[1, 0], 4).unwrap(), [1, 3]);
    assert!(morph_order(&[0], &[-1], 1).is_err());
    assert!(morph_order(&[-1], &[0], 1).is_err());
    assert!(morph_order(&[1], &[0], 1).is_err());
}

#[test]
fn morph_cache_requires_a_complete_matching_surface() {
    let src = Surface {
        positions: vec![[1., -2., 3.]],
        uvs: vec![[-0., 0.5]],
    };
    let mut bytes = Vec::new();
    src.write_cache(&mut bytes, 42).unwrap();
    let mut dst = Surface::default();
    assert!(dst.read_cache(bytes.as_slice(), 43, 1).is_err());
    assert!(dst.read_cache(bytes.as_slice(), 42, 2).is_err());
    for end in 0..bytes.len() {
        assert!(dst.read_cache(&bytes[..end], 42, 1).is_err());
    }
    dst.read_cache(bytes.as_slice(), 42, 1).unwrap();
    assert_eq!(dst.positions, src.positions);
    assert_eq!(dst.uvs, src.uvs);
    assert!(dst.uvs[0][0].is_sign_negative());
}

#[test]
fn morph_deltas_follow_face_order_even_with_split_uvs() {
    let original = expand::<2>(&[0., 1., 2., 3.], &[1, 0, 1]).unwrap();
    let target = expand::<2>(&[0.5, 0., -0., 3., 1., -2.], &[2, 1, 0]).unwrap();
    let mut delta = [0.; 6];
    subtract(&mut delta, &target, &original);
    assert_eq!(delta, [-1., -5., -0., 2., -1.5, -3.]);
    assert!(delta[2].is_sign_negative());
    assert!(expand::<3>(&[0.; 3], &[0, 1]).is_err());
}
