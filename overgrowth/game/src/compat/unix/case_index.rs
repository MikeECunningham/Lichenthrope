//! Linux mod search tries the same absent paths for every shader and dialogue.
//! Index directory *names* on misses. Never cache file access, contents, or
//! the winning mod. The exact spelling always wins on a case-sensitive disk.
use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::OsStr,
    fs::{self, Metadata},
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::Path,
};

const DIRECTORIES: usize = 48;
const NAMES: usize = 8192;
const PER_DIRECTORY: usize = 4096;

#[derive(Eq, PartialEq)]
struct Stamp {
    device: u64,
    inode: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl From<Metadata> for Stamp {
    fn from(m: Metadata) -> Self {
        Self {
            device: m.dev(),
            inode: m.ino(),
            modified: (m.mtime(), m.mtime_nsec()),
            changed: (m.ctime(), m.ctime_nsec()),
        }
    }
}

struct Directory {
    stamp: Stamp,
    names: HashMap<Vec<u8>, Vec<u8>>,
}

// No locking between parallel asset readers. Entries are valid only as
// long as the identity AND timestamps of the directory still match.
thread_local! {
    static DIRECTORY: RefCell<Vec<Directory>> = const { RefCell::new(Vec::new()) };
}

fn index(dir: &Path, stamp: Stamp) -> Option<Directory> {
    let mut names = HashMap::new();
    for (i, entry) in fs::read_dir(dir).ok()?.enumerate() {
        if i >= PER_DIRECTORY {
            return None;
        }
        let name = entry.ok()?.file_name();
        let bytes = name.as_bytes();
        if bytes.is_ascii() {
            // Keep the first readdir match, as in caseCorrectFilename.
            names
                .entry(bytes.to_ascii_lowercase())
                .or_insert_with(|| bytes.to_vec());
        }
    }
    if stamp != Stamp::from(fs::metadata(dir).ok()?) {
        return None;
    }
    Some(Directory { stamp, names })
}

fn component(dir: &Path, stamp: Stamp, name: &mut [u8]) -> Option<bool> {
    DIRECTORY.with_borrow_mut(|cache| {
        let entry = match cache.iter().rposition(|d| d.stamp == stamp) {
            Some(i) => cache.remove(i),
            None => {
                let entry = index(dir, stamp)?;
                let mut total =
                    entry.names.len() + cache.iter().map(|d| d.names.len()).sum::<usize>();
                while cache.len() >= DIRECTORIES || total > NAMES {
                    total -= cache.remove(0).names.len();
                }
                entry
            }
        };
        let found = entry.names.get(&name.to_ascii_lowercase());
        if let Some(spelling) = found {
            name.copy_from_slice(spelling);
        }
        let matched = found.is_some();
        cache.push(entry);
        Some(matched)
    })
}

fn path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

/// Return None to use the original locale-aware scan for non-ASCII names,
/// oversized directories, permissions errors or concurrent changes.
pub(super) fn correct(bytes: &mut [u8]) -> Option<()> {
    for ch in &mut *bytes {
        if *ch == b'\\' {
            *ch = b'/';
        }
    }
    // A mod root often has the correct case but lacks Data/GLSL or
    // Data/Dialogues. Work back from the leaf to the nearest existing
    // directory instead of probing every part of a long absolute prefix.
    let mut checked = 0;
    while checked < bytes.len() && !path(bytes).exists() {
        let mut end = bytes.len();
        let (start, stamp) = loop {
            let start = bytes[..end]
                .iter()
                .rposition(|c| *c == b'/')
                .map_or(0, |i| i + 1);
            let parent = if start == 0 {
                Path::new(".")
            } else {
                path(&bytes[..start])
            };
            if let Ok(md) = fs::metadata(parent) {
                break (start, Stamp::from(md));
            }
            if start <= checked {
                return None;
            }
            end = start - 1;
        };
        if start < checked || start == end {
            break;
        }
        let (parent, rest) = bytes.split_at_mut(start);
        let name = &mut rest[..end - start];
        if !name.is_ascii() {
            return None;
        }
        let dir = if parent.is_empty() {
            Path::new(".")
        } else {
            path(parent)
        };
        if !component(dir, stamp, name)? {
            break;
        }
        checked = end + 1;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_live_names_and_preserves_exact_case() {
        let root = std::env::temp_dir().join(format!("lich-case-check-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let test = |input: &str, output: &str| {
            let mut bytes = root.join(input).as_os_str().as_bytes().to_vec();
            assert!(correct(&mut bytes).is_some());
            assert_eq!(path(&bytes), root.join(output));
        };
        let dir = root.join("Data");
        fs::create_dir(&dir).unwrap();
        test("data\\dialogue.txt", "Data/dialogue.txt");
        fs::write(dir.join("Dialogue.txt"), b"").unwrap();
        test("data/dialogue.txt", "Data/Dialogue.txt");
        fs::write(dir.join("dialogue.txt"), b"").unwrap();
        test("Data/dialogue.txt", "Data/dialogue.txt");
        test("DATA/dialogue.txt", "Data/dialogue.txt");
        fs::rename(&dir, root.join("Old")).unwrap();
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("DIALOGUE.txt"), b"").unwrap();
        test("data/dialogue.txt", "Data/DIALOGUE.txt");
        test("Data/nonexistent/x\\y", "Data/nonexistent/x/y");
        assert!(correct(&mut [0xff]).is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
