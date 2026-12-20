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
