// SPDX-License-Identifier: Apache-2.0
//! Avoid querying the GL driver on every vertex attribute bind. Recording
//! creation and retirement here also catches reuse of a stale mesh handle.
#![forbid(unsafe_code)]
use bevy_platform::collections::HashSet;
use std::cell::RefCell;

#[derive(Default)]
pub(crate) struct Names {
    // Common small integer names cost one indexed load. Some drivers use
    // a sparse name space. Never size an allocation from a large GL name.
    dense: Vec<bool>,
    sparse: HashSet<u32>,
}
impl Names {
    pub(crate) fn contains(&self, n: u32) -> bool {
        if let Some(&known) = self.dense.get(n as usize) {
            known
        } else {
            n >= 65536 && self.sparse.contains(&n)
        }
    }
    fn set(&mut self, name: u32, live: bool) {
        if name == 0 {
            return;
        }
        if name >= 65536 {
            if live {
                self.sparse.insert(name);
            } else {
                self.sparse.remove(&name);
            }
        } else {
            let i = name as usize;
            if self.dense.len() <= i {
                if !live {
                    return;
                }
                self.dense.resize(i + 1, false);
            }
            self.dense[i] = live;
        }
    }
}
thread_local! {
    static NAMES:RefCell<Names>=RefCell::default();
}
pub(super) fn track(name: u32, live: bool) {
    NAMES.with_borrow_mut(|set| set.set(name, live))
}
pub(crate) fn with<R>(read: impl FnOnce(&Names) -> R) -> R {
    NAMES.with_borrow(read)
}
pub(crate) fn reset() {
    NAMES.set(Names::default());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_names_do_not_resize_the_dense_cache_and_retired_names_disappear() {
        let mut names = Names::default();
        for n in [0, 1, 3, 65_536, 200928384, u32::MAX] {
            assert!(!names.contains(n));
            names.set(n, true);
            assert_eq!(names.contains(n), n != 0);
            names.set(n, false);
            assert!(!names.contains(n));
        }
        assert_eq!(names.dense.len(), 4);
    }
}
