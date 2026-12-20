// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Authored navigation is a portable, validated ZIP (or MSET) and XML
//! pair. Runtime bakes are local to the particular level and layout. The
//! editor is the only code permitted to write the portable form.
use crate::{
    AssetPath,
    internal::{atomic_file::publish, path, zip_util},
};
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::CString,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Store {
    Authored,
    Local { terrain: bool, inputs: [u8; 16] },
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Meta {
    ignore_version: String,
    ignore_hash: String,
    version: Option<String>,
    level_hash: Option<String>,
}

fn agrees(ignore: &str, actual: Option<&str>, expected: &str) -> bool {
    match ignore.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => true,
        "0" | "false" | "no" | "off" => actual == Some(expected),
        _ => false,
    }
}

fn compatible(xml: &[u8], hash: &str) -> bool {
    // Wolfire's editor exported a nonstandard 2.0 declaration in front of
    // an ordinary UTF-8 document. Only skip that specific declaration.
    let xml = xml
        .strip_prefix(b"\xef\xbb\xbf")
        .unwrap_or(xml)
        .trim_ascii_start();
    let xml = if xml.starts_with(br#"<?xml version="2.0""#) {
        let Some(end) = xml.windows(2).position(|t| t == b"?>") else {
            return false;
        };
        &xml[end + 2..]
    } else {
        xml
    };
    let Ok(meta) = quick_xml::de::from_reader::<_, Meta>(xml) else {
        return false;
    };
    agrees(&meta.ignore_version, meta.version.as_deref(), "1")
        && agrees(&meta.ignore_hash, meta.level_hash.as_deref(), hash)
}

fn locate(relative: &Path, mask: u32) -> Option<PathBuf> {
    let s = CString::new(relative.as_os_str().as_bytes()).ok()?;
    let mut dst = [0u8; 2048];
    // File lookup consults the mounted data roots, including overrides.
    if unsafe {
        crate::calls::find_file_path_3_with_required(
            s.as_ptr().cast_mut().cast(),
            dst.as_mut_ptr(),
            dst.len() as i32,
            mask as i32,
            false,
        )
    } == -1
    {
        return None;
    }
    path::buffer_path(&dst)
}

pub(super) fn pair(hash: &str, meta: &Path, mesh: &Path, packed: bool) -> Option<Vec<u8>> {
    if !compatible(&fs::read(meta).ok()?, hash) {
        return None;
    }
    let bytes = fs::read(mesh).ok()?;
    if packed {
        zip_util::single(&bytes).ok()
    } else {
        Some(bytes)
    }
}

fn location(level: &AssetPath, store: Store, hash: &str) -> Option<PathBuf> {
    let folder = match store {
        Store::Authored => "Data/LevelNavmeshes",
        _ => "Cache/Navigation/v2",
    };
    let mut file = level.parallel("Data/Levels", folder)?;
    match store {
        Store::Authored => file.as_mut_os_string().push(".nav"),
        Store::Local { terrain, inputs } => {
            let layout = if terrain { "bare" } else { "play" };
            file.as_mut_os_string().push(format!(
                ".{layout}.{hash}.{:032x}.nav",
                u128::from_le_bytes(inputs)
            ));
        }
    }
    Some(file)
}

pub(super) fn load(level: &AssetPath, store: Store, mut accept: impl FnMut(&[u8]) -> bool) -> bool {
    let Some(hash) = level.file_hash() else {
        return false;
    };
    let Some(path) = location(level, store, &hash) else {
        return false;
    };
    if store != Store::Authored {
        let Some(root) = level.write_directory() else {
            return false;
        };
        let local = root.join(path);
        let found = fs::read(&local).is_ok_and(|bytes| accept(&bytes));
        if found {
            eprintln!("Reused local navigation {}", local.display());
        }
        return found;
    }
    for mask in [
        super::K_WRITE_DIR | super::K_MOD_WRITE_DIRS,
        super::K_DATA_PATHS | super::K_MOD_PATHS,
    ] {
        let Some(meta) = locate(&path.with_extension("nav.xml"), mask) else {
            continue;
        };
        let archive = locate(&path.with_extension("nav.zip"), mask);
        let packed = archive.is_some();
        let Some(mesh) = archive.or_else(|| locate(&path, mask)) else {
            continue;
        };
        if pair(&hash, &meta, &mesh, packed).is_some_and(|bytes| accept(&bytes)) {
            return true;
        }
    }
    false
}

pub(super) fn save(
    level: &AssetPath,
    store: Store,
    name: &[u8],
    bytes: &[u8],
    vertices: &[f32],
    faces: &[u32],
) -> io::Result<()> {
    let hash = level.file_hash().ok_or(io::ErrorKind::InvalidInput)?;
    let relative = location(level, store, &hash).ok_or(io::ErrorKind::InvalidInput)?;
    let path = if store == Store::Authored
        && unsafe { crate::internal::config::lookup::boolean("allow_game_dir_save") }
    {
        relative
    } else {
        level
            .write_directory()
            .ok_or(io::ErrorKind::NotFound)?
            .join(relative)
    };
    if store != Store::Authored {
        publish(&path, |out| out.write_all(bytes))?;
        eprintln!("Cached generated navigation {}", path.display());
        return Ok(());
    }
    let zip = zip_util::pack_one(&[name, b".nav"].concat(), bytes)?;
    publish(&path.with_extension("nav.zip"), |out| out.write_all(&zip))?;
    if !vertices.is_empty() && !faces.is_empty() {
        publish(&path.with_extension("nav.obj"), |out| {
            for &[x, y, z] in vertices.as_chunks::<3>().0 {
                writeln!(out, "v {x} {y} {z}")?;
            }
            for &[a, b, c] in faces.as_chunks::<3>().0 {
                writeln!(out, "f {} {} {}", a + 1, b + 1, c + 1)?;
            }
            Ok(())
        })?;
    }
    let name = String::from_utf8_lossy(name);
    let label = quick_xml::escape::escape(name);
    publish(&path.with_extension("nav.xml"), |out| {
        writeln!(
            out,
            "<?xml version=\"1.0\"?>\n<NavMeshMeta><Level>{label}</Level><IgnoreHash>false</IgnoreHash><LevelHash>{hash}</LevelHash><IgnoreVersion>false</IgnoreVersion><Version>1</Version></NavMeshMeta>"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_version_and_hash_are_checked_unless_explicitly_overridden() {
        let xml=br#"<?xml version="2.0"?><NavMeshMeta><IgnoreHash>false</IgnoreHash><LevelHash>abc</LevelHash><IgnoreVersion>0</IgnoreVersion><Version>1</Version></NavMeshMeta>"#;
        assert!(compatible(xml, "abc"));
        assert!(!compatible(xml, "bad"));
        assert!(compatible(b"<NavMeshMeta><IgnoreHash>true</IgnoreHash><IgnoreVersion>yes</IgnoreVersion></NavMeshMeta>","x"));
        assert!(!compatible(b"<NavMeshMeta><IgnoreHash>true</IgnoreHash><IgnoreVersion>invalid</IgnoreVersion></NavMeshMeta>","x"));
        assert!(!compatible(b"", "abc"));
    }
    #[test]
    fn cache_publication_does_not_replace_a_good_file_on_short_write() {
        let path = std::env::temp_dir().join(format!("navigation-{}.nav", std::process::id()));
        publish(&path, |w| w.write_all(b"ok")).unwrap();
        assert!(
            publish(&path, |w| {
                w.write_all(b"partial")?;
                Err(io::ErrorKind::WriteZero.into())
            })
            .is_err()
        );
        assert_eq!(fs::read(&path).unwrap(), b"ok");
        fs::remove_file(path).unwrap();
    }
}
