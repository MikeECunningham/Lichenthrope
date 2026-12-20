// SPDX-License-Identifier: Apache-2.0
//! A mod change invalidates the next lookup. Build outside the publication
//! lock because asset discovery can call back into the mod loader.
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};

pub(super) struct Cache<T> {
    revision: AtomicU64,
    published: Mutex<Option<(u64, Arc<T>)>>,
}
impl<T> Cache<T> {
    pub const fn new() -> Self {
        Self {
            revision: AtomicU64::new(1),
            published: Mutex::new(None),
        }
    }
    pub fn invalidate(&self) {
        self.revision.fetch_add(1, Ordering::AcqRel);
    }
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }
    pub fn get(&self, load: impl Fn() -> T) -> (u64, Arc<T>) {
        loop {
            let epoch = self.revision();
            {
                let guard = self.published.lock().unwrap();
                if let Some((rev, value)) = guard.as_ref()
                    && *rev == epoch
                {
                    return (epoch, Arc::clone(value));
                }
            }
            let value = Arc::new(load());
            let mut guard = self.published.lock().unwrap();
            if self.revision() != epoch {
                continue;
            }
            if let Some((rev, old)) = guard.as_ref()
                && *rev == epoch
            {
                return (epoch, Arc::clone(old));
            }
            let prior = guard.replace((epoch, Arc::clone(&value)));
            drop(guard);
            drop(prior);
            return (epoch, value);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_invalidation_during_load_discards_the_old_result() {
        let cache = Cache::new();
        let (_, original) = cache.get(|| 1);
        cache.invalidate();
        let stage = std::cell::Cell::new(0);
        let (epoch, next) = cache.get(|| {
            let visit = stage.get() + 1;
            stage.set(visit);
            if visit == 1 {
                cache.invalidate();
            }
            visit + 1
        });
        assert_eq!((*original, *next, epoch), (1, 3, 3));
        let (_, again) = cache.get(|| panic!("unexpected reload"));
        assert!(Arc::ptr_eq(&again, &next));
    }
    #[test]
    fn callers_share_one_complete_revision() {
        let cache = Cache::new();
        let both = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            let (c, b) = (&cache, &both);
            let worker = |i| {
                scope.spawn(move || {
                    c.get(|| {
                        b.wait();
                        i
                    })
                })
            };
            let first = worker(1);
            let second = worker(2);
            let (_, a) = first.join().unwrap();
            let (_, b) = second.join().unwrap();
            assert!(Arc::ptr_eq(&a, &b));
        });
    }
}
