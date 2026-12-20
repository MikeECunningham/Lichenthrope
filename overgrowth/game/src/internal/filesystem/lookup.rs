//! Existence cache shared by worker asset loads and the main thread.
//! Both path bytes and the set of roots to search are significant.
use std::collections::BTreeMap;
use std::sync::Mutex;

struct Index {
    generation: u64,
    files: BTreeMap<i32, BTreeMap<Vec<u8>, bool>>,
}

pub(super) struct Cache(Mutex<Index>);

impl Cache {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(Index {
            generation: 0,
            files: BTreeMap::new(),
        }))
    }

    pub(super) fn probe(&self, flags: i32, path: &[u8], check: impl Fn() -> bool) -> bool {
        loop {
            let generation = {
                let index = self.0.lock().unwrap();
                if let Some(result) = index.files.get(&flags).and_then(|files| files.get(path)) {
                    return *result;
                }
                index.generation
            };

            // A filesystem check can block or reenter lookup. Never hold the
            // index lock across it. A mod reload can replace the search paths
            // while we are away, in which case the old answer has expired.
            let exists = check();
            let mut index = self.0.lock().unwrap();
            if index.generation == generation {
                return *index
                    .files
                    .entry(flags)
                    .or_default()
                    .entry(path.to_vec())
                    .or_insert(exists);
            }
        }
    }

    pub(super) fn invalidate(&self) {
        let mut index = self.0.lock().unwrap();
        index.generation = index.generation.wrapping_add(1);
        let old = std::mem::take(&mut index.files);
        drop(index);
        drop(old);
    }
}

#[cfg(test)]
mod tests {
    use super::Cache;
    use std::sync::Barrier;

    #[test]
    fn negative_hits_and_byte_paths_are_scoped_to_search_roots() {
        let cache = Cache::new();
        assert!(!cache.probe(1, b"a|\xff", || false));
        assert!(cache.probe(2, b"a|\xff", || true));
        assert!(cache.probe(1, b"a|\xfe", || true));
        assert!(!cache.probe(1, b"a|\xff", || panic!("cached absence")));
        assert!(cache.probe(2, b"a|\xff", || panic!("cached presence")));
        cache.invalidate();
        assert!(cache.probe(1, b"a|\xff", || true));
    }

    #[test]
    fn changing_mods_during_a_probe_cannot_restore_a_stale_hit() {
        let cache = Cache::new();
        let gate = Barrier::new(2);
        std::thread::scope(|scope| {
            let original = scope.spawn(|| {
                cache.probe(1, b"mod", || {
                    gate.wait();
                    gate.wait();
                    true
                })
            });
            gate.wait();
            cache.invalidate();
            assert!(!cache.probe(1, b"mod", || false));
            gate.wait();
            assert!(!original.join().unwrap());
        });
        assert!(!cache.probe(1, b"mod", || panic!("stale result replaced the new one")));
    }

    #[test]
    fn lookup_retries_if_invalidation_left_the_path_unresolved() {
        let cache = Cache::new();
        let calls = std::cell::Cell::new(0);
        assert!(cache.probe(1, b"mod", || {
            calls.set(calls.get() + 1);
            if calls.get() == 1 {
                cache.invalidate();
                false
            } else {
                true
            }
        }));
        assert_eq!(calls.get(), 2);
    }
}
