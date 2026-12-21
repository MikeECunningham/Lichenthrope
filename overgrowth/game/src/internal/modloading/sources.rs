//! Source groups are local UI state. Reconciliation still orders providers
//! by manifest identity, independent of Steam library or drive letter.
use super::priority::Folder;
use crate::xml::events::{self, Event};
use lichenthrope_storage::OsStrExt;
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    sync::{LazyLock, RwLock},
};

pub(crate) const LOCAL: i32 = 0;
pub(crate) const WORKSHOP: i32 = 1;
const FIRST_FOLDER: i32 = 2;

#[derive(Default)]
struct Catalog {
    sources: Vec<(String, String)>,
    workshop: Vec<PathBuf>,
    groups: BTreeMap<Vec<u8>, i32>,
    revision: u64,
}

static CATALOG: LazyLock<RwLock<Catalog>> = LazyLock::new(Default::default);

fn clean(input: &str) -> Option<String> {
    let path = input.trim();
    let path = path
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(path);
    let mut path = path.replace('\\', "/");
    if path.is_empty()
        || path.len() >= 2048 - 32
        || path.starts_with("//")
        || path.contains(['\0', '\r', '\n'])
    {
        return None;
    }
    while path.contains("//") {
        path = path.replace("//", "/");
    }
    while path.len() > 1 && path.ends_with('/') && !path.ends_with(":/") {
        path.pop();
    }
    Some(path)
}

fn bytes(path: &Path) -> Vec<u8> {
    #[cfg(windows)]
    return lichenthrope_storage::game_path(path).into_bytes();
    #[cfg(not(windows))]
    path.as_os_str().as_bytes().to_vec()
}

fn manifest_id(input: &mut Vec<u8>) -> Vec<u8> {
    // Match the engine's TinyXML dialect. A broken manifest still gets
    // a row with a diagnostic but cannot shadow a working package.
    events::normalize(input);
    let mut id = None;
    let mut depth = 0;
    let mut reading = false;
    let scan = events::parse(input, 4, 0, false, |_, event| match event {
        Event::Element(name) => {
            depth += 1;
            if depth == 2 {
                reading = name == b"Id";
            }
        }
        Event::Text(value, _) if reading && depth == 2 && id.is_none() => {
            id = Some(value.into_owned());
        }
        Event::Close => depth -= 1,
        _ => {}
    });
    if scan.error.is_none() {
        id.unwrap_or_default()
    } else {
        Vec::new()
    }
}

fn local_mods(root: &Path) -> PathBuf {
    let mut path = root.to_owned();
    for dir in ["Data", "Mods"] {
        let exact = path.join(dir);
        if !exact.is_dir()
            && let Ok(mut children) = fs::read_dir(&path)
            && let Some(d) = children.find_map(|child| {
                let item = child.ok()?;
                item.file_name()
                    .eq_ignore_ascii_case(dir)
                    .then(|| item.path())
            })
        {
            path = d;
        } else {
            path = exact;
        }
    }
    path
}

fn workshop_folders(roots: &[PathBuf], clients: &[PathBuf]) -> Vec<PathBuf> {
    // Explicit --game-data works even on a machine with no Steam client.
    let installed = roots
        .iter()
        .filter_map(|p| p.parent()?.parent())
        .filter(|apps| {
            apps.file_name()
                .is_some_and(|f| f.eq_ignore_ascii_case("steamapps"))
        })
        .map(Path::to_owned);
    let libraries = clients
        .iter()
        .flat_map(|root| crate::steam::library::libraries(root))
        .map(|root| root.join("steamapps"));
    let mut found = BTreeSet::new();
    installed
        .chain(libraries)
        .map(|apps| apps.join("workshop/content/25000"))
        .filter(|dir| {
            dir.is_dir() && found.insert(dir.canonicalize().unwrap_or_else(|_| dir.clone()))
        })
        .collect()
}

#[derive(Default)]
struct Discovery {
    catalog: Catalog,
    paths: Vec<Folder>,
    installed: BTreeSet<Vec<u8>>,
}

impl Discovery {
    fn scan(&mut self, root: &Path, group: i32, checkout: bool) {
        let paths = if group >= FIRST_FOLDER && root.join("mod.xml").is_file() {
            vec![root.to_owned()]
        } else {
            let Ok(dir) = fs::read_dir(root) else { return };
            let mut paths: Vec<_> = dir
                .flatten()
                .filter(|entry| {
                    group != WORKSHOP || entry.file_name().as_bytes().iter().all(u8::is_ascii_digit)
                })
                .map(|entry| entry.path())
                .collect();
            paths.sort();
            paths
        };
        for path in paths {
            let manifest = path.join("mod.xml");
            if !manifest.is_file() {
                continue;
            }
            let path = bytes(&path);
            if path.len() + 8 >= 2048 || self.catalog.groups.contains_key(&path) {
                continue;
            }
            let Ok(mut input) = fs::read(manifest) else {
                continue;
            };
            let id = manifest_id(&mut input);
            if (checkout && id.is_empty()) || (!id.is_empty() && !self.installed.insert(id.clone()))
            {
                continue;
            }
            self.catalog.groups.insert(path.clone(), group);
            self.paths.push(Folder { path, id });
        }
    }

    fn read(
        roots: &[PathBuf],
        write: &Path,
        workshop: &[PathBuf],
        enabled: bool,
        extra: Vec<(String, String)>,
    ) -> Self {
        let mut next = Self::default();
        let local = local_mods(write);
        let show = |path: &Path| String::from_utf8_lossy(&bytes(path)).into_owned();
        next.catalog.sources.push((String::new(), show(&local)));
        next.catalog.workshop = workshop.to_vec();
        next.catalog.sources.push((String::new(), String::new()));
        for root in roots {
            next.scan(&local_mods(root), LOCAL, false);
        }
        next.scan(&local, LOCAL, false);
        for root in roots {
            next.scan(&root.join("mod"), LOCAL, true);
        }
        if enabled {
            for folder in workshop {
                next.scan(folder, WORKSHOP, false);
            }
        }
        for (key, path) in extra {
            if let Some(path) = clean(&path) {
                next.scan(Path::new(&path), next.catalog.sources.len() as i32, false);
                next.catalog.sources.push((key, path));
            }
        }
        next
    }
}

pub(super) unsafe fn discover() -> Vec<Folder> {
    use crate::internal::{config, filesystem};
    let roots: Vec<_> = filesystem::mounts()
        .data
        .iter()
        .map(|m| PathBuf::from(OsStr::from_bytes(m.path.to_bytes())))
        .collect();
    let write = Path::new(OsStr::from_bytes(filesystem::write_dir().to_bytes()));
    let workshop = workshop_folders(&roots, &crate::steam::library::clients());
    let enabled = unsafe {
        !config::config_has_key(
            config::global_config(),
            crate::c_text(c"steam_workshop_mods"),
        ) || config::lookup::boolean("steam_workshop_mods")
    };
    let mut next = Discovery::read(&roots, write, &workshop, enabled, unsafe {
        config::mod_folders()
    });
    let mut current = CATALOG.write().unwrap();
    next.catalog.revision = current.revision.wrapping_add(1);
    *current = next.catalog;
    next.paths
}

pub(crate) fn revision() -> u64 {
    CATALOG.read().unwrap().revision
}

pub(crate) fn group(path: &[u8]) -> i32 {
    CATALOG
        .read()
        .unwrap()
        .groups
        .get(path)
        .copied()
        .unwrap_or(LOCAL)
}

pub(crate) extern "C" fn count() -> i32 {
    CATALOG.read().unwrap().sources.len() as i32
}

pub(crate) fn path(group: i32) -> String {
    let catalog = CATALOG.read().unwrap();
    if group == WORKSHOP {
        return catalog
            .workshop
            .iter()
            .map(|dir| String::from_utf8_lossy(&bytes(dir)).into_owned())
            .collect::<Vec<_>>()
            .join("\n");
    }
    catalog
        .sources
        .get(group as usize)
        .map(|s| s.1.clone())
        .unwrap_or_default()
}

pub(crate) unsafe fn change(group: i32, folder: &str) -> &'static str {
    use crate::internal::config;
    if group == -1 {
        let Some(path) = clean(folder).filter(|p| Path::new(p).is_absolute()) else {
            return "Enter the full path to a local folder.";
        };
        if !Path::new(&path).is_dir() {
            return "This folder could not be opened.";
        }
        let catalog = CATALOG.read().unwrap();
        let canonical = Path::new(&path).canonicalize().ok();
        let mut dirs = catalog
            .sources
            .iter()
            .filter(|s| !s.1.is_empty())
            .map(|s| Path::new(&s.1))
            .chain(catalog.workshop.iter().map(PathBuf::as_path));
        if dirs.any(|dir| {
            dir == Path::new(&path)
                || canonical
                    .as_ref()
                    .is_some_and(|key| dir.canonicalize().as_ref().ok() == Some(key))
        }) {
            return "This folder is already listed.";
        }
        drop(catalog);
        let slots = unsafe { config::mod_folders() };
        let mut slot = 0;
        while slots.iter().any(|(k, _)| k == &format!("mod_path{slot}")) {
            slot += 1;
        }
        unsafe { config::change_mod_folder(&format!("mod_path{slot}"), Some(&path)) };
    } else if group >= FIRST_FOLDER
        && folder.is_empty()
        && let Some((key, _)) = CATALOG.read().unwrap().sources.get(group as usize)
    {
        unsafe { config::change_mod_folder(key, None) };
    } else {
        return "Choose a custom folder to remove.";
    }
    ""
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Library(PathBuf);

    impl Library {
        fn new() -> Self {
            let path =
                std::env::temp_dir().join(format!("mod-scan-{:x}", getrandom::u64().unwrap()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn add(&self, relative: &str, id: &str) -> PathBuf {
            let path = self.0.join(relative);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("mod.xml"), format!("<Mod><Id>{id}</Id></Mod>")).unwrap();
            path
        }
    }

    impl Drop for Library {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn installed_game_and_external_steam_libraries_are_searched_once() {
        let fixture = Library::new();
        let root = &fixture.0;
        let steam = root.join("Steam");
        let other = root.join("secondary library");
        let game = other.join("steamapps/common/Overgrowth");
        let expected = [
            other.join("steamapps/workshop/content/25000"),
            steam.join("steamapps/workshop/content/25000"),
        ];
        for folder in &expected {
            fs::create_dir_all(folder).unwrap();
        }
        let path = other.display().to_string().replace('\\', r"\\");
        fs::write(
            steam.join("steamapps/libraryfolders.vdf"),
            format!("\"1\" \"{path}\"\n  \"path\" \"{path}\"\n\"25000\" \"500\"\n"),
        )
        .unwrap();
        assert_eq!(workshop_folders(&[game], &[]), &expected[..1]);
        assert_eq!(
            workshop_folders(&[], std::slice::from_ref(&steam)),
            [expected[1].clone(), expected[0].clone()]
        );
        assert_eq!(
            workshop_folders(&[other.join("steamapps/common/Overgrowth")], &[steam]),
            expected
        );
    }

    #[test]
    fn first_provider_wins_across_workshop_and_multiple_custom_folders() {
        let fixture = Library::new();
        let root = &fixture.0;
        let local = fixture.add("retail/Data/Mods/base", "built-in");
        let profile = fixture.add("profile/Data/Mods/local", "local");
        fixture.add("retail/mod/dev", "local");
        fixture.add("workshop/10", "built-in");
        let workshop = fixture.add("workshop/20", "shared");
        fixture.add("workshop/downloading", "pending");
        let custom = fixture.add("extra folder/copy", "shared");
        let direct = fixture.add("single", "only");
        let scan = |enabled| {
            Discovery::read(
                &[root.join("retail")],
                &root.join("profile"),
                &[root.join("workshop")],
                enabled,
                vec![
                    (
                        "mod_path2".into(),
                        root.join("extra folder").display().to_string(),
                    ),
                    ("mod_path10".into(), format!("\"{}/\"", direct.display())),
                ],
            )
        };
        let initial = scan(true);
        assert_eq!(initial.paths.len(), 4);
        let groups = &initial.catalog.groups;
        assert_eq!(groups[&bytes(&local)], LOCAL);
        assert_eq!(groups[&bytes(&profile)], LOCAL);
        assert_eq!(groups[&bytes(&workshop)], WORKSHOP);
        assert_eq!(groups[&bytes(&direct)], FIRST_FOLDER + 1);
        assert!(!groups.contains_key(&bytes(&custom)));

        let disabled = scan(false);
        assert_eq!(disabled.paths.len(), 4);
        assert!(!disabled.catalog.groups.contains_key(&bytes(&workshop)));
        assert_eq!(disabled.catalog.groups[&bytes(&custom)], FIRST_FOLDER);
        fs::remove_file(custom.join("mod.xml")).unwrap();
        assert_eq!(scan(false).paths.len(), 3);
        assert_eq!(scan(true).paths.len(), 4);
    }

    #[test]
    fn folder_input_is_one_local_path() {
        assert_eq!(
            clean(" \"C:\\Games\\More Mods\\\" ").as_deref(),
            Some("C:/Games/More Mods")
        );
        assert_eq!(
            clean("/home//user/packs///").as_deref(),
            Some("/home/user/packs")
        );
        for path in [
            "",
            "  ",
            "\"\"",
            "/one\nmod_path2: /two",
            "foo\0bar",
            r"\\host\share",
        ] {
            assert!(clean(path).is_none(), "{path:?}");
        }
    }
}
