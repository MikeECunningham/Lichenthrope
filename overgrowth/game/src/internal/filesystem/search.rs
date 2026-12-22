// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! One search order for single and multi-result lookups. Only the roots of
//! the current mount table are borrowed. No winning path is cached here.
use super::{
    ERROR, K_ABS_PATH, K_DATA_PATHS, K_MOD_PATHS, K_MOD_WRITE_DIRS, K_NO_PATH, K_WRITE_DIR, Ptr,
    ffi, mounts,
};
use crate::AssetPath;
use std::ffi::CStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Origin {
    kind: u32,
    owner: i32,
}

const ORDER: [u32; 5] = [
    K_MOD_PATHS,
    K_DATA_PATHS,
    K_MOD_WRITE_DIRS,
    K_WRITE_DIR,
    K_ABS_PATH,
];

/// Do not resolve a truncated name. It can identify a different file.
/// Embedded slashes match AssemblePath, including doubled slashes.
fn join<'a>(dst: &'a mut [u8], prefix: &[u8], name: &[u8]) -> Option<&'a mut [u8]> {
    let slash = !prefix.is_empty() && !prefix.ends_with(b"/") && !name.starts_with(b"/");
    let start = prefix.len() + usize::from(slash);
    let end = start.checked_add(name.len())?;
    let dst = dst.get_mut(..=end)?;
    dst[..prefix.len()].copy_from_slice(prefix);
    if slash {
        dst[prefix.len()] = b'/';
    }
    dst[start..end].copy_from_slice(name);
    dst[end] = 0;
    Some(dst)
}

/// Keep the snapshot alive for the whole lookup. Handling a mod cache
/// request may reenter the loader, so never hold a registry lock here.
fn roots(
    roots: &mounts::Mounts,
    write_dir: &[u8],
    flags: u32,
    mut visit: impl FnMut(Origin, &[u8]) -> bool,
) {
    for kind in ORDER {
        if flags & kind == 0 {
            continue;
        }
        if kind == K_WRITE_DIR || kind == K_ABS_PATH {
            let prefix = if kind == K_ABS_PATH {
                &[][..]
            } else {
                write_dir
            };
            if visit(
                Origin {
                    kind,
                    owner: crate::globals::CORE_GAME_MOD_ID,
                },
                prefix,
            ) {
                return;
            }
            continue;
        }
        let entries = if kind == K_DATA_PATHS {
            &roots.data
        } else {
            &roots.mods
        };
        for entry in entries {
            let origin = Origin {
                kind,
                owner: entry.id,
            };
            let root = if kind == K_MOD_WRITE_DIRS {
                &entry.cache
            } else {
                &entry.path
            };
            if visit(origin, root.to_bytes()) {
                return;
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Query {
    First,
    All,
}

/// A candidate is complete and NUL-terminated. Case correction can change
/// spelling in place, retaining the length. Write directories are exact.
fn readable(path: &mut [u8], kind: u32, query: Query) -> bool {
    assert_eq!(path.last(), Some(&0));
    // SAFETY: the only caller passes the prefix returned by join.
    unsafe {
        if kind == K_MOD_PATHS
            || kind == K_DATA_PATHS
            || (kind == K_ABS_PATH && query == Query::First)
        {
            ffi::case_correct(path.as_mut_ptr());
        }
        ffi::check_file_access(path.as_mut_ptr())
    }
}

/// The result slice includes a NUL. Stop once the caller has filled its
/// result slots. Common lookups require no allocation.
fn search(
    name: &CStr,
    flags: i32,
    required: bool,
    query: Query,
    scratch: &mut [u8],
    mut hit: impl FnMut(Origin, &[u8]) -> bool,
) -> i32 {
    let flags = if flags as u32 & (K_DATA_PATHS | K_WRITE_DIR) != 0 {
        match crate::generated::local(name.to_bytes()) {
            Ok(true) => K_WRITE_DIR as i32,
            Ok(false) => flags,
            Err(error) => {
                eprintln!("Cannot resolve generated level: {error}");
                return 0;
            }
        }
    } else {
        flags
    };
    let mut found = 0;
    let mut probe = |origin: Origin, root: &[u8]| {
        let Some(candidate) = join(scratch, root, name.to_bytes()) else {
            return false;
        };
        if !readable(candidate, origin.kind, query) {
            return false;
        }
        found += 1;
        hit(origin, candidate)
    };
    roots(
        &mounts(),
        super::write_dir().to_bytes(),
        flags as u32,
        &mut probe,
    );
    if found == 0 && required {
        let line = if query == Query::First { 359 } else { 472 };
        crate::logging::Line::new(ERROR, b"__", b"filesystem.cpp", line)
            .bytes(b"Unable to find \"")
            .bytes(name.to_bytes())
            .bytes(b"\" in any of the requested locations.")
            .newline();
    }
    found
}

pub(crate) fn locate(name: &CStr, flags: i32, required: bool) -> AssetPath {
    let _zone = crate::graphics::frame_timers::zone(c"FindFilePath");
    AssetPath::resolve(name, |scratch, kind, module| {
        search(name, flags, required, Query::First, scratch, |origin, _| {
            *kind = origin.kind as i32;
            *module = origin.owner;
            true
        }) == 1
    })
}

/// Adapter for caller-owned byte buffers. The caller supplies distinct
/// storage for paths and each optional parallel array. The unused tail
/// of each output buffer may be uninitialized.
unsafe fn into_slots(
    path: Ptr,
    outputs: Ptr,
    width: i32,
    count: i32,
    flags: i32,
    required: bool,
    kinds: Ptr,
    modules: Ptr,
    query: Query,
) -> i32 {
    if width <= 0 || count <= 0 || path.is_null() || outputs.is_null() {
        return 0;
    }
    let width = width as usize;
    // Some editor calls request larger buffers than the engine Path.
    let mut local = [0u8; 2048];
    let mut large;
    let scratch = if width <= local.len() {
        &mut local[..width]
    } else {
        large = vec![0; width];
        &mut large
    };
    let mut index = 0;
    unsafe {
        let name = CStr::from_ptr(path.cast());
        search(name, flags, required, query, scratch, |origin, file| {
            let dst = outputs.add(index * width);
            std::ptr::copy_nonoverlapping(file.as_ptr(), dst, file.len());
            if !kinds.is_null() {
                kinds.cast::<u32>().add(index).write_unaligned(origin.kind);
            }
            if !modules.is_null() {
                modules
                    .cast::<i32>()
                    .add(index)
                    .write_unaligned(origin.owner);
            }
            index += 1;
            index == count as usize
        })
    }
}

pub(crate) unsafe extern "C" fn find_file_path_3(
    path: Ptr,
    buf: Ptr,
    size: i32,
    flags: i32,
    required: bool,
    kind: Ptr,
    module: Ptr,
) -> i32 {
    let _zone = crate::graphics::frame_timers::zone(c"FindFilePath");
    unsafe {
        if into_slots(
            path,
            buf,
            size,
            1,
            flags,
            required,
            kind,
            module,
            Query::First,
        ) == 1
        {
            return 0;
        }
        if !kind.is_null() {
            kind.cast::<u32>().write_unaligned(K_NO_PATH);
        }
        if !buf.is_null() && size > 0 {
            buf.write(0);
        }
    }
    -1
}
pub(crate) unsafe extern "C" fn find_file_paths(
    path: Ptr,
    bufs: Ptr,
    width: i32,
    count: i32,
    flags: i32,
    required: bool,
    kinds: Ptr,
    modules: Ptr,
) -> i32 {
    unsafe {
        into_slots(
            path,
            bufs,
            width,
            count,
            flags,
            required,
            kinds,
            modules,
            Query::All,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_names_keep_their_bytes_and_space_for_a_terminator() {
        let mut buf = [0xaa; 9];
        assert_eq!(join(&mut buf, b"mod", b"skin").unwrap(), b"mod/skin\0");
        assert_eq!(join(&mut buf, b"mod/", b"/abc").unwrap(), b"mod//abc\0");
        assert_eq!(join(&mut buf, b"", b"/ab\xff").unwrap(), b"/ab\xff\0");
        assert_eq!(join(&mut buf, b"foo", b"/bar").unwrap(), b"foo/bar\0");
        let orig = buf;
        assert!(join(&mut buf, b"foo", b"12345").is_none());
        assert_eq!(buf, orig);
        assert!(join(&mut [], b"", b"").is_none());
    }
    #[test]
    fn reads_precede_writes_and_literal_path_is_last() {
        let mut table = mounts::Mounts::default();
        let core = crate::globals::CORE_GAME_MOD_ID;
        table.register(K_DATA_PATHS, c"/game/".into(), core, Default::default());
        table.register(K_MOD_PATHS, c"/a/".into(), 5, c"/cache/a/".into());
        table.register(K_MOD_PATHS, c"/b/".into(), 9, c"/cache/b/".into());
        let collect = |table: &mounts::Mounts, flags, stop| {
            let mut result = Vec::new();
            roots(table, b"/user/", flags, |origin, dir| {
                result.push((
                    origin.kind,
                    origin.owner,
                    std::str::from_utf8(dir).unwrap().to_owned(),
                ));
                origin.owner == stop
            });
            result
        };
        assert_eq!(
            collect(&table, super::super::K_ANY_PATH, 0),
            [
                (K_MOD_PATHS, 5, "/a/".into()),
                (K_MOD_PATHS, 9, "/b/".into()),
                (K_DATA_PATHS, core, "/game/".into()),
                (K_MOD_WRITE_DIRS, 5, "/cache/a/".into()),
                (K_MOD_WRITE_DIRS, 9, "/cache/b/".into()),
                (K_WRITE_DIR, core, "/user/".into()),
                (K_ABS_PATH, core, "".into()),
            ]
        );
        table.register(K_MOD_PATHS, c"/a/".into(), 11, c"/cache/c/".into());
        assert_eq!(
            collect(&table, K_MOD_PATHS | K_WRITE_DIR, 9),
            [(K_MOD_PATHS, 9, "/b/".into())]
        );
        assert_eq!(
            collect(&table, K_MOD_WRITE_DIRS | K_ABS_PATH, 11),
            [
                (K_MOD_WRITE_DIRS, 9, "/cache/b/".into()),
                (K_MOD_WRITE_DIRS, 11, "/cache/c/".into())
            ]
        );
        assert!(collect(&table, K_NO_PATH, 5).is_empty());
    }
}
