// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Lookups involving the active module registry and cache paths.
mod record;
use lichenthrope_storage::OsStrExt;
pub use record::AssetPath;
use record::CAP;
pub(crate) use record::{
    absolute_string, assign, full, full_string, new, original, requested_string, source, valid,
};
use std::{
    ffi::OsStr,
    path::{Component, Path, PathBuf},
};

pub(crate) fn buffer_path(buf: &[u8]) -> Option<PathBuf> {
    let n = buf.iter().position(|&b| b == 0)?;
    (n > 0 && n < buf.len() - 1).then(|| PathBuf::from(OsStr::from_bytes(&buf[..n])))
}

fn parallel(name: &Path, base: &Path, folder: &Path) -> Option<PathBuf> {
    let parent = name
        .parent()?
        .strip_prefix(base)
        .unwrap_or(Path::new("unknown_source"));
    if !parent
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return None;
    }
    let stem = name.file_stem()?;
    if stem == "." || stem == ".." {
        return None;
    }
    Some(folder.join(parent).join(stem))
}

impl AssetPath {
    /// The filesystem stores paths as NUL-terminated byte arrays. Borrow
    /// these fields only for synchronous reads at the engine boundary.
    pub(crate) fn file_hash(&self) -> Option<String> {
        if !self.valid() {
            return None;
        }
        unsafe { crate::utility::hash::get_file_hash(self.resolved.as_ptr().cast_mut()) }.text()
    }
    pub(crate) fn write_directory(&self) -> Option<PathBuf> {
        let mut root = [0; CAP];
        let mut module = self.module;
        unsafe {
            super::filesystem::get_write_path_2(
                (&raw mut module).cast(),
                root.as_mut_ptr(),
                CAP as u64,
            )
        }
        buffer_path(&root)
    }
    pub(crate) fn parallel(&self, base: &str, folder: &str) -> Option<PathBuf> {
        if !self.valid() {
            return None;
        }
        let mut relative = Self::default();
        unsafe {
            crate::calls::with_text(self.resolved(), |name| {
                super::filesystem::find_shortest_path2((&raw mut relative).cast(), name);
            });
        }
        let name = if relative.valid() {
            relative.requested()
        } else {
            self.requested()
        };
        parallel(
            Path::new(OsStr::from_bytes(name)),
            Path::new(base),
            Path::new(folder),
        )
    }
}

#[cfg(test)]
mod parallel_tests {
    use super::*;
    #[test]
    fn navigation_paths_mirror_the_level_tree_and_cannot_escape_the_write_root() {
        let find = |p: &str| parallel(Path::new(p), Path::new("Data/Levels"), Path::new("cache"));
        assert_eq!(
            find("Data/Levels/night/hill.x.xml").unwrap(),
            Path::new("cache/night/hill.x")
        );
        assert_eq!(
            find("/other/terrain.xml").unwrap(),
            Path::new("cache/unknown_source/terrain")
        );
        assert!(find("Data/Levels/../../elsewhere.xml").is_none());
        assert!(find("Data/Levels/...xml").is_none());
    }
}
