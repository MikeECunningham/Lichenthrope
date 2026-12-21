//! Renderer-owned shader sources, include dependencies and packaged stages.
//! Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
//! SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use super::{
    FRAGMENT, GEOM, K_GEOMETRY, K_TESSELATION, TESS_CTRL, TESS_EVAL, VERTEX,
    program::UNLOADED,
    source::{self, Features, Stage},
};
use crate::internal::{file_ops, filesystem};
use bevy_platform::collections::HashMap;
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, CString, OsStr},
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

const PATHS: i32 = 1 | 4; // Game data and mod overlays
const EXTENSIONS: [&[u8]; 5] = [b".vert", b".frag", b".geom", b".tess_ctrl", b".tess_eval"];

pub(super) fn path(directory: &[u8], name: &[u8], stage: u32) -> Vec<u8> {
    EXTENSIONS
        .get(stage as usize)
        .map_or_else(Vec::new, |suffix| [directory, name, suffix].concat())
}

fn resolve(name: &[u8]) -> Option<Vec<u8>> {
    let name = CString::new(name).ok()?;
    let p = filesystem::locate(&name, PATHS, false);
    p.valid().then(|| p.resolved().to_owned())
}

fn short(name: &[u8]) -> &[u8] {
    name.split(|&c| c == b' ').next().unwrap_or_default()
}

pub(super) fn exists(directory: &[u8], name: &[u8]) -> bool {
    [VERTEX, FRAGMENT]
        .into_iter()
        .all(|stage| resolve(&path(directory, short(name), stage)).is_some())
}

fn write_directory() -> PathBuf {
    PathBuf::from(OsStr::from_bytes(filesystem::write_dir().to_bytes())).join("Data")
}

pub(super) fn manifest(name: &[u8], flags: u32) {
    let file = write_directory().join("shader_manifest.txt");
    if let Ok(mut f) = fs::OpenOptions::new().append(true).create(true).open(file) {
        let _ = f.write_all(&[format!("{flags}\t").as_bytes(), name, b"\n"].concat());
    }
}

fn modified(path: &[u8]) -> i64 {
    file_ops::modified(path).unwrap_or(-1)
}

struct Prepared {
    stage: Stage,
    source: CString,
    dependencies: Vec<(Vec<u8>, i64)>,
}

impl Prepared {
    fn read(
        directory: &[u8],
        path: &[u8],
        kind: u32,
        defines: &[&[u8]],
        features: Features,
    ) -> Result<Self, String> {
        let source = file_ops::read(path)
            .map_err(|e| format!("Could not load {}: {e}", String::from_utf8_lossy(path)))?;
        let mut dependencies = vec![(path.to_vec(), modified(path))];
        let mut stage = source::prepare(path, kind, &source, defines, features, |include| {
            let relative = [directory, include].concat();
            let resolved = resolve(&relative).ok_or_else(|| {
                format!(
                    "Could not find shader include file: {}",
                    String::from_utf8_lossy(&relative)
                )
            })?;
            let bytes = file_ops::read(&resolved).map_err(|e| {
                format!("Could not load {}: {e}", String::from_utf8_lossy(&relative))
            })?;
            dependencies.push((resolved.clone(), modified(&resolved)));
            Ok(bytes)
        })?;
        let source = CString::new(std::mem::take(&mut stage.source))
            .map_err(|_| format!("Embedded NUL in {}", String::from_utf8_lossy(path)))?;
        Ok(Self {
            stage,
            source,
            dependencies,
        })
    }
}

pub(super) struct Shader {
    pub full_name: Arc<[u8]>,
    pub kind: u32,
    pub handle: u32,
    pub dump: Vec<u8>,
    defines: Arc<[Box<[u8]>]>,
    prepared: Prepared,
}

impl Shader {
    pub fn stage(&self) -> &Stage {
        &self.prepared.stage
    }
    pub fn source(&self) -> &CStr {
        &self.prepared.source
    }
    pub fn changed(&self) -> bool {
        self.prepared
            .dependencies
            .iter()
            .any(|(path, when)| modified(path) != *when)
    }
    pub fn reload(&mut self, directory: &[u8], features: Features) -> Result<u32, String> {
        let definitions = self.defines.iter().map(AsRef::as_ref).collect::<Vec<_>>();
        self.prepared = Prepared::read(
            directory,
            &self.prepared.dependencies[0].0,
            self.kind,
            &definitions,
            features,
        )?;
        Ok(std::mem::replace(&mut self.handle, UNLOADED))
    }
    pub fn dump_source(&mut self) {
        let name = self
            .full_name
            .rsplit(|c| matches!(c, b'/' | b'\\'))
            .next()
            .unwrap_or_default();
        self.dump = if let Some(hash) = name.iter().position(|&c| c == b'#') {
            let base = name[..hash].trim_ascii_end();
            let ext = EXTENSIONS[self.kind as usize];
            [base.strip_suffix(ext).unwrap_or(base), &name[hash..], ext].concat()
        } else {
            name.to_vec()
        };
        let dir = write_directory().join("CompiledShaders");
        if fs::create_dir_all(&dir).is_ok() {
            let _ = fs::write(
                dir.join(OsStr::from_bytes(&self.dump)),
                self.source().to_bytes(),
            );
        }
    }
}

#[derive(Default)]
pub(super) struct Catalog {
    names: HashMap<Arc<[u8]>, i32>,
    pub shaders: Vec<Shader>,
}

impl Catalog {
    pub fn get(&self, id: i32) -> Option<&Shader> {
        self.shaders.get(id as usize)
    }
    pub fn get_mut(&mut self, id: i32) -> Option<&mut Shader> {
        self.shaders.get_mut(id as usize)
    }
    pub fn assemble(
        &mut self,
        directory: &[u8],
        name: &[u8],
        flags: u32,
        features: impl Fn() -> Features,
    ) -> Result<[i32; 5], String> {
        let mut defines = definitions(name);
        let flags = if crate::globals::direct3d() {
            if short(name) == b"billboard" {
                defines.push(b"BILLBOARD_QUAD");
            }
            0
        } else {
            flags
        };
        let paths: [Vec<u8>; 5] =
            std::array::from_fn(|kind| path(directory, short(name), kind as u32));
        let mut enabled = [true, true, false, false, false];
        for (kind, flag, define) in [
            (GEOM, K_GEOMETRY, b"HAS_GEOM".as_slice()),
            (TESS_EVAL, K_TESSELATION, b"HAS_TESS_EVAL"),
            (TESS_CTRL, K_TESSELATION, b"HAS_TESS_CTRL"),
        ] {
            if flags & flag != 0 && resolve(&paths[kind as usize]).is_some() {
                enabled[kind as usize] = true;
                defines.push(define);
            }
        }
        let mut ids = [-1; 5];
        let stored: Arc<[Box<[u8]>]> = defines.iter().copied().map(Box::from).collect();
        for stage in [VERTEX, FRAGMENT, GEOM, TESS_EVAL, TESS_CTRL] {
            let i = stage as usize;
            if !enabled[i] {
                continue;
            }
            let mut full = paths[i].clone();
            for define in &defines {
                full.extend_from_slice(b" #");
                full.extend_from_slice(define);
            }
            if let Some(&id) = self.names.get(full.as_slice()) {
                ids[i] = id;
                continue;
            }
            let resolved = resolve(&paths[i]).ok_or_else(|| {
                format!(
                    "Could not find path for shader: {}",
                    String::from_utf8_lossy(&paths[i])
                )
            })?;
            let prepared = Prepared::read(directory, &resolved, stage, &defines, features())?;
            let id = i32::try_from(self.shaders.len()).map_err(|_| "Too many shader stages")?;
            let full_name = Arc::<[u8]>::from(full);
            self.names.insert(full_name.clone(), id);
            self.shaders.push(Shader {
                full_name,
                kind: stage,
                handle: UNLOADED,
                dump: Vec::new(),
                defines: stored.clone(),
                prepared,
            });
            ids[i] = id;
        }
        Ok(ids)
    }
}

// As in the original renderer, only words beginning after the last '#' in a
// token and containing at least three bytes become preprocessor definitions.
fn definitions(name: &[u8]) -> Vec<&[u8]> {
    name.split(|c| matches!(c, b' ' | 0))
        .filter_map(|word| {
            let i = word.iter().rposition(|&c| c == b'#')?;
            let value = &word[i + 1..];
            (value.len() >= 3).then_some(value)
        })
        .collect()
}

#[derive(Default)]
pub(super) struct Packages {
    entries: HashMap<String, HashMap<u32, PathBuf>>,
    filter: Vec<u8>,
}
impl Packages {
    pub fn load(root: &[u8], filter: &[u8]) -> Self {
        if root.is_empty() {
            return Self::default();
        }
        let folder = Path::new(OsStr::from_bytes(root));
        match fs::read(folder.join("index.json"))
            .ok()
            .and_then(|file| Self::parse(folder, filter, &file))
        {
            Some(v) => v,
            None => {
                eprintln!("No Vulkan-built shader index in {}", folder.display());
                Self::default()
            }
        }
    }
    fn parse(folder: &Path, filter: &[u8], file: &[u8]) -> Option<Self> {
        let input = file.split(|&b| b == 0xff).next()?;
        let data = serde_json::from_slice::<serde_json::Value>(input).ok()?;
        let mut packages = Self {
            filter: filter.to_vec(),
            ..Self::default()
        };
        let mut add = |entry: &serde_json::Value| {
            let Some(name) = entry["name"].as_str() else {
                return;
            };
            let Some(index) = entry["index"].as_u64() else {
                return;
            };
            let flags = entry["flags"].as_u64().unwrap_or(0) as u32;
            packages
                .entries
                .entry(name.to_owned())
                .or_default()
                .insert(flags, folder.join(format!("{index:04}")));
        };
        match data {
            serde_json::Value::Array(entries) => entries.iter().for_each(&mut add),
            serde_json::Value::Object(entries) => entries.values().for_each(&mut add),
            _ => return None,
        }
        Some(packages)
    }
    pub fn lookup(&self, name: &[u8], flags: u32) -> Option<&Path> {
        if !self.filter.is_empty() && !name.windows(self.filter.len()).any(|w| w == self.filter) {
            return None;
        }
        Some(
            self.entries
                .get(std::str::from_utf8(name).ok()?)?
                .get(&flags)?
                .as_path(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stage_names_and_defines_keep_the_original_order() {
        let name = b"env #WET #LO #ALPHA  #WET #X#LOUD";
        assert_eq!(path(b"mod/", short(name), TESS_EVAL), b"mod/env.tess_eval");
        assert_eq!(
            definitions(name),
            [b"WET".as_slice(), b"ALPHA", b"WET", b"LOUD"]
        );
    }
    #[test]
    fn package_flags_and_substring_filter_are_both_required() {
        let data=br#"[{"name":"abcd","flags":1,"index":3},{"name":"abcd","flags":0,"index":4},{"name":"other","flags":0,"index":5}]"#;
        let packages = Packages::parse(Path::new("test"), b"bc", data).unwrap();
        assert_eq!(packages.lookup(b"abcd", 1).unwrap(), Path::new("test/0003"));
        assert_eq!(packages.lookup(b"abcd", 0).unwrap(), Path::new("test/0004"));
        assert_eq!(packages.lookup(b"abcd", 2), None);
        assert_eq!(packages.lookup(b"other", 0), None);
    }
}
