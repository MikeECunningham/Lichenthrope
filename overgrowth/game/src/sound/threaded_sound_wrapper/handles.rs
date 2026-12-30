//! Public IDs belong to the game. Device handles only exist on the mixer
//! thread and can be reused by the next device. Never publish one to gameplay.
#![forbid(unsafe_code)]

use std::{collections::BTreeMap, fmt, sync::Mutex};

static PUBLIC: Mutex<Directory> = Mutex::new(Directory {
    last: 0,
    live: BTreeMap::new(),
});

#[derive(Clone, Default)]
pub(crate) struct Description {
    id: [u8; 8],
    name: [u8; 32],
    kind: &'static str,
}

impl fmt::Display for Description {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn label(b: &[u8]) -> std::borrow::Cow<'_, str> {
            String::from_utf8_lossy(b.split(|c| *c == 0).next().unwrap_or_default())
        }
        write!(
            f,
            "{} {}: {}",
            label(&self.id),
            label(&self.name),
            self.kind
        )
    }
}

#[derive(Default)]
struct Directory {
    last: u64,
    live: BTreeMap<u64, Description>,
}
impl Directory {
    fn create(&mut self, id: [u8; 8]) -> u64 {
        loop {
            self.last = self.last.wrapping_add(1).max(1);
            if let std::collections::btree_map::Entry::Vacant(entry) = self.live.entry(self.last) {
                entry.insert(Description {
                    id,
                    ..Default::default()
                });
                return self.last;
            }
        }
    }
}

pub(super) fn create(id: [u8; 8]) -> u64 {
    PUBLIC.lock().unwrap().create(id)
}

pub(super) fn describe(id: u64, name: &[u8], kind: &'static str) {
    if let Some(entry) = PUBLIC.lock().unwrap().live.get_mut(&id) {
        let len = name.len().min(entry.name.len() - 1);
        entry.name[..len].copy_from_slice(&name[..len]);
        entry.name[len] = 0;
        entry.kind = kind;
    }
}

pub(super) fn exists(id: u64) -> bool {
    PUBLIC.lock().unwrap().live.contains_key(&id)
}

pub(crate) fn count() -> usize {
    PUBLIC.lock().unwrap().live.len()
}

/// Only the expanded debug panel needs a snapshot. Format after unlocking.
pub(crate) fn descriptions() -> Vec<Description> {
    PUBLIC.lock().unwrap().live.values().cloned().collect()
}

#[derive(Default)]
pub(super) struct Mixer {
    handles: BTreeMap<u64, u64>,
    retired: Vec<u64>,
}

impl Mixer {
    pub(super) fn assign(&mut self, id: u64, device: u64) {
        self.handles.insert(id, device);
    }
    pub(super) fn resolve(&self, id: u64) -> u64 {
        self.handles.get(&id).copied().unwrap_or_default()
    }

    // Device calls can reenter the sound API. Check liveness outside the lock.
    pub(super) fn retain(&mut self, valid: impl FnMut(u64) -> bool) {
        self.sweep(&PUBLIC, valid)
    }

    fn sweep(&mut self, directory: &Mutex<Directory>, mut valid: impl FnMut(u64) -> bool) {
        self.handles.retain(|&id, device| {
            if valid(*device) {
                true
            } else {
                self.retired.push(id);
                false
            }
        });
        if !self.retired.is_empty() {
            let mut directory = directory.lock().unwrap();
            for id in self.retired.drain(..) {
                directory.live.remove(&id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_restart_invalidates_only_dispatched_handles() {
        let registry = Mutex::new(Directory::default());
        let mut mix = Mixer::default();
        let reserve = || registry.lock().unwrap().create(*b"contact\0");
        let a = reserve();
        let b = reserve();
        mix.assign(a, 931);
        mix.assign(b, 932);
        let pending = reserve();
        mix.sweep(&registry, |handle| {
            assert!(registry.try_lock().is_ok());
            handle == 932
        });
        assert_eq!(mix.resolve(a), 0);
        assert_eq!(mix.resolve(b), 932);
        assert_eq!(mix.resolve(pending), 0);
        mix.sweep(&registry, |_| false);
        let mut directory = registry.lock().unwrap();
        assert_eq!(directory.live.len(), 1);
        assert!(directory.live.contains_key(&pending));
        directory.last = u64::MAX;
        let first = directory.create([0; 8]);
        assert_eq!(first, 1);
        directory.last = u64::MAX;
        assert_eq!(directory.create([0; 8]), 2);
    }
}
