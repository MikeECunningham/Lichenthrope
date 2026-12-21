//! Installation discovery is confined to setup. Replays store a portable
//! content key, never the user's Steam library path.
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

#[path = "../game/src/steam/library.rs"]
mod steam;

fn game_data(root: &Path) -> Option<PathBuf> {
    root.join("Characters/turner.xml")
        .is_file()
        .then(|| root.canonicalize().ok())
        .flatten()
}

fn install(path: &Path) -> Option<PathBuf> {
    game_data(path).or_else(|| game_data(&path.join("Data")))
}

fn steam_data(root: &Path) -> Option<PathBuf> {
    steam::libraries(root).find_map(|dir| game_data(&dir.join("steamapps/common/Overgrowth/Data")))
}

fn discover() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("OVERGROWTH_DATA")
        && let Some(root) = install(Path::new(&path))
    {
        return Some(root);
    }
    if let Some(root) = steam::clients().iter().find_map(|root| steam_data(root)) {
        return Some(root);
    }
    game_data(Path::new("Data"))
}

pub fn data() -> Option<PathBuf> {
    // One immutable install per process. Avoid re-reading library metadata
    // and walking symlinks once for every mesh in a chapter.
    static DATA: OnceLock<Option<PathBuf>> = OnceLock::new();
    DATA.get_or_init(discover).clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn secondary_library_is_discovered_without_touching_steam() {
        use std::fs;
        let root = std::env::temp_dir().join(format!("lt-library-{}", std::process::id()));
        let extra = root.join("Second Drive");
        let data = extra.join("steamapps/common/Overgrowth/Data");
        fs::create_dir_all(data.join("Characters")).unwrap();
        fs::write(data.join("Characters/turner.xml"), "").unwrap();
        fs::create_dir_all(root.join("steamapps")).unwrap();
        assert_eq!(install(&data), install(data.parent().unwrap()));
        for key in ["path", "1"] {
            let text = format!(
                "\"libraryfolders\"\n{{\n\t\"label\" \"junk\"\n\t\"{key}\"\t\t\"{}\"\n}}",
                extra.display().to_string().replace('\\', "\\\\")
            );
            fs::write(root.join("steamapps/libraryfolders.vdf"), text).unwrap();
            assert_eq!(steam_data(&root).unwrap(), data.canonicalize().unwrap());
        }
        fs::remove_dir_all(root).unwrap();
    }
}
