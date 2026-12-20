//! Installation discovery is confined to setup. Replays store a portable
//! content key, never the user's Steam library path.
use crate::model::Arena;
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

#[path = "../overgrowth/src/installation.rs"]
mod installation;
pub use installation::data;

pub const DEFAULT_MAP: &str = "Levels/arenas/stucco_courtyard_arena.xml";
pub fn default_arena() -> Result<Arena, String> {
    let root = data().ok_or("Set OVERGROWTH_DATA to your installed Overgrowth Data directory.")?;
    crate::import::load(&root.join(DEFAULT_MAP))
}
pub(crate) fn under(root: &Path, key: &str) -> Option<PathBuf> {
    let path = Path::new(key.strip_prefix("Data/").unwrap_or(key));
    if !path
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        return None;
    }
    // Legacy campaign XML was frequently authored on a case-insensitive file system.
    // Prefer the literal name. Resolve mismatches in sorted, deterministic order.
    let file = root.join(path).canonicalize().ok().or_else(|| {
        let mut dir = root.to_path_buf();
        for part in path.components() {
            let name = part.as_os_str();
            let next = dir.join(name);
            dir = if next.exists() {
                next
            } else {
                std::fs::read_dir(&dir)
                    .ok()?
                    .flatten()
                    .filter(|f| f.file_name().eq_ignore_ascii_case(name))
                    .map(|f| f.path())
                    .min()?
            }
            .canonicalize()
            .ok()?;
            if !dir.starts_with(root) {
                return None;
            }
        }
        Some(dir)
    })?;
    (file.starts_with(root) && file.is_file()).then_some(file)
}
/// Use stable manifest IDs for Workshop content. No absolute paths or
/// arbitrary script-supplied search directories enter a timeline.
fn external(id: &str) -> Option<PathBuf> {
    static CATALOG: OnceLock<std::collections::BTreeMap<String, Option<PathBuf>>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            let mut map = std::collections::BTreeMap::new();
            for (path, info) in crate::mods::manifest::discover(&crate::mods::manifest::roots()) {
                let Ok(p) = info else { continue };
                let Some(dir) = path.parent() else { continue };
                let Ok(root) = dir.join("Data").canonicalize() else {
                    continue;
                };
                if !root.starts_with(dir) {
                    continue;
                }
                map.entry(p.id)
                    .and_modify(|v| *v = None)
                    .or_insert(Some(root));
            }
            map
        })
        .get(id)?
        .clone()
}
pub fn asset(key: &str) -> Option<PathBuf> {
    let path = key.strip_prefix("Data/").unwrap_or(key);
    if let Some(relative) = path.strip_prefix("@mods/") {
        let (id, file) = relative.split_once('/')?;
        return under(&external(id)?, file);
    }
    under(&data()?, path)
}
/// A per-scene reader passed to all parallel mesh and texture jobs.
#[derive(Default)]
pub struct AssetsForLevel(Option<PathBuf>);
impl AssetsForLevel {
    pub fn new(file: &Path) -> Self {
        let root = file
            .ancestors()
            .find(|p| p.file_name().is_some_and(|n| n == "Data"));
        Self(
            root.filter(|p| p.parent().is_some_and(|m| m.join("mod.xml").is_file()))
                .map(PathBuf::from),
        )
    }
    pub fn get(&self, key: &str) -> Option<PathBuf> {
        self.0
            .as_deref()
            .and_then(|root| under(root, key))
            .or_else(|| asset(key))
    }
}
