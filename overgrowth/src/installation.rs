//! Installation discovery is confined to setup. Replays store a portable
//! content key, never the user's Steam library path.
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

// Steam's libraryfolders.vdf uses quoted "path" keys in the current schema
// and quoted numeric keys in older versions. Paths may contain spaces.
fn libraries(vdf: &str) -> impl Iterator<Item = PathBuf> + '_ {
    vdf.lines().filter_map(|line| {
        let pair = line.trim_start().strip_prefix('"')?;
        let (key, rest) = pair.split_once('"')?;
        if key != "path" && key.parse::<u32>().is_err() {
            return None;
        }
        let value = rest.trim_start().strip_prefix('"')?.split_once('"')?.0;
        let path = PathBuf::from(value.replace(r"\\", r"\"));
        path.is_absolute().then_some(path)
    })
}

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
    let installed = |dir: &Path| game_data(&dir.join("steamapps/common/Overgrowth/Data"));
    installed(root).or_else(|| {
        let text = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")).ok()?;
        libraries(&text).find_map(|library| installed(&library))
    })
}

#[cfg(windows)]
fn registered_steam() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    let mut path = vec![0u16; 32768];
    let mut bytes = (path.len() * size_of::<u16>()) as u32;
    // The wide API includes the NUL in the returned byte count.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            windows_sys::w!("Software\\Valve\\Steam"),
            windows_sys::w!("SteamPath"),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            path.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 || bytes < 4 || bytes % 2 != 0 {
        return None;
    }
    let dir = PathBuf::from(std::ffi::OsString::from_wide(
        &path[..bytes as usize / 2 - 1],
    ));
    dir.is_absolute().then_some(dir)
}

fn discover() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("OVERGROWTH_DATA")
        && let Some(root) = install(Path::new(&path))
    {
        return Some(root);
    }
    #[cfg(windows)]
    if let Some(root) = registered_steam().as_deref().and_then(steam_data) {
        return Some(root);
    }
    if let Some(home) = std::env::var_os("HOME") {
        for dir in [
            ".local/share/Steam",
            ".steam/steam",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam",
            "Library/Application Support/Steam",
        ] {
            if let Some(root) = steam_data(&Path::new(&home).join(dir)) {
                return Some(root);
            }
        }
    }
    for key in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(p) = std::env::var_os(key)
            && let Some(root) = steam_data(&Path::new(&p).join("Steam"))
        {
            return Some(root);
        }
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
