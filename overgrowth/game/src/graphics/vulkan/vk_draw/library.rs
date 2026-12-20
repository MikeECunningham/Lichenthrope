// Copyright Overgrowth Online contributors (crxhvrd)
// SPDX-License-Identifier: Apache-2.0
//! The menu and level workers must see the same ordered list of layouts.
//! Drop the lock before shader reflection, driver calls or a possible retry.
use super::pipeline;
use lichenthrope_storage::OsStrExt;
use std::{
    collections::BTreeSet,
    ffi::OsStr,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
};

const LIMIT: usize = 20000;
type Lines = BTreeSet<Arc<[u8]>>;

pub(super) struct Library {
    cache: PathBuf,
    lines: RwLock<Lines>,
}

fn load(lines: &mut Lines, dir: &Path) {
    if let Ok(bytes) = fs::read(dir.join("pipelines.txt")) {
        merge(lines, &bytes);
    }
}
fn merge(lines: &mut Lines, bytes: &[u8]) {
    // Only a newline commits the preceding record. A crashed writer may
    // leave a partial final record, which must never be sent to a driver.
    for part in bytes.split_inclusive(|&b| b == b'\n') {
        let Some(row) = part.strip_suffix(b"\n") else {
            continue;
        };
        let row = row.strip_suffix(b"\r").unwrap_or(row);
        if row.contains(&b'\r') {
            let clean: Vec<_> = row.iter().copied().filter(|&c| c != b'\r').collect();
            if !clean.is_empty() {
                lines.insert(clean.into());
            }
        } else if !row.is_empty() {
            lines.insert(row.into());
        }
    }
}

impl Library {
    pub(super) fn open(shipped: &[u8], local: &[u8]) -> Self {
        let mut lines = Lines::new();
        if !shipped.is_empty() {
            load(&mut lines, Path::new(OsStr::from_bytes(shipped)));
        }
        let dir = Path::new(OsStr::from_bytes(local));
        load(&mut lines, dir);
        Self {
            cache: dir.join("pipelines.txt"),
            lines: RwLock::new(lines),
        }
    }
    pub(super) fn driver_cache(&self) -> PathBuf {
        self.cache.with_extension("cache")
    }

    pub(super) fn snapshot(&self) -> Vec<Arc<[u8]>> {
        self.lines
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .cloned()
            .collect()
    }
    /// On the first draw of a new layout, save it for later launches.
    /// Cached records stay usable even on a read-only filesystem.
    pub(super) fn remember(&self, build: impl FnOnce() -> Vec<u8>) -> bool {
        let mut lines = self.lines.write().unwrap_or_else(|e| e.into_inner());
        if lines.len() >= LIMIT {
            return false;
        }
        let mut row = build();
        if lines.contains(row.as_slice()) {
            return true;
        }
        lines.insert(row.as_slice().into());
        row.push(b'\n');
        if let Some(parent) = self.cache.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut out) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.cache)
        {
            let _ = out.write_all(&row);
        }
        true
    }
}

pub(super) type Program = (Vec<u8>, u32);
pub(super) fn programs(lines: Vec<Arc<[u8]>>, samples: i32) -> Vec<Program> {
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for line in &lines {
        if let Some(record) = pipeline::decode(line, samples)
            && seen.insert((record.name, record.flags))
        {
            result.push((record.name.to_vec(), record.flags));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merged_records_keep_first_occurrence_of_each_program_in_line_order() {
        let mut lines = Lines::new();
        for (name, stage, mode, depth) in [
            ("z", 0, "1", 11),
            ("a", 1, "1", 9),
            ("z", 0, "1", 9),
            ("a", 2, "M", 0),
            ("b", 1, "1", 8),
        ] {
            let row = format!(
                "2|{mode}|{stage}|{name}|37|{depth}|1|S|4|3|2|1|0|1||0,0,0,0,0,0,0,0,0,0,0,0,0,0,0"
            );
            merge(
                &mut lines,
                format!("{row}\r\n\n{row}\nincomplete").as_bytes(),
            );
        }
        assert_eq!(lines.len(), 5);
        assert_eq!(
            programs(lines.iter().cloned().collect(), 1),
            [(vec![b'z'], 0), (vec![b'a'], 1), (vec![b'b'], 1)]
        );
        assert_eq!(programs(lines.into_iter().collect(), 4), [(vec![b'a'], 2)]);
    }
}
