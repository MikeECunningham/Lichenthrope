//! The standalone client and its mod loader consult the same Steam libraries.
use std::path::{Path, PathBuf};

// Steam's libraryfolders.vdf uses quoted "path" keys in the current schema
// and quoted numeric keys in older versions. Paths may contain spaces.
fn configured(vdf: &str) -> impl Iterator<Item = PathBuf> + '_ {
    vdf.lines().filter_map(|line| {
        let pair = line.trim_start().strip_prefix('"')?;
        let (key, rest) = pair.split_once('"')?;
        if key != "path" && key.parse::<u32>().is_err() {
            return None;
        }
        let value = rest.trim_start().strip_prefix('"')?.split_once('"')?.0;
        let path = PathBuf::from(value.replace(r"\\", r"\"));
        #[cfg(windows)]
        if !matches!(path.components().next(), Some(std::path::Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_))) {
            return None;
        }
        path.is_absolute().then_some(path)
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

pub(crate) fn clients() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    #[cfg(windows)]
    roots.extend(registered_steam());
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        roots.push(Path::new(&dir).join("Steam"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        for dir in [
            ".local/share/Steam",
            ".steam/steam",
            ".steam/root",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam",
            "Library/Application Support/Steam",
        ] {
            roots.push(Path::new(&home).join(dir));
        }
    }
    for key in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(p) = std::env::var_os(key) {
            roots.push(Path::new(&p).join("Steam"));
        }
    }
    roots
}

pub(crate) fn libraries(root: &Path) -> impl Iterator<Item = PathBuf> {
    let text =
        std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    std::iter::once(root.to_path_buf()).chain(configured(&text).collect::<Vec<_>>())
}
