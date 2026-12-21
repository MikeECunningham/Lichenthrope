// Based on Asset/assetmanagerthreadhandler.cpp, copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
//! Background work owns its inputs and returns a complete Rust value. The
//! asset manager keeps responsibility for assigning IDs, running synchronous
//! loader steps and calling scripts. No loader address enters a task.
#![forbid(unsafe_code)]

use bevy_tasks::{Task, block_on};
use std::sync::{Arc, Mutex};

enum Load<T> {
    Reading(Task<T>),
    Complete(Arc<T>),
}

/// The owner can replace the pending task (for example after mounting a
/// different mod). A late worker can never write to a newer generation.
pub(crate) struct ReadAhead<T>(Mutex<Option<Load<T>>>);

impl<T: Send + Sync + 'static> ReadAhead<T> {
    pub const fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub fn replace(&self, read: impl FnOnce() -> T + Send + 'static) {
        let job = crate::job::data_pool().spawn(async move { read() });
        *self.0.lock().unwrap() = Some(Load::Reading(job));
    }

    pub fn clear(&self) {
        *self.0.lock().unwrap() = None;
    }

    /// Wait only at first consumption. The worker has no back-reference to
    /// this slot. Release the lock before running any code that loads assets.
    pub fn snapshot(&self) -> Option<Arc<T>> {
        let mut slot = self.0.lock().unwrap();
        let data = match slot.take()? {
            Load::Complete(data) => data,
            Load::Reading(job) => Arc::new(block_on(job)),
        };
        *slot = Some(Load::Complete(data.clone()));
        Some(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn active_readers_keep_their_generation_through_reload_and_clear() {
        let slot = ReadAhead::new();
        assert!(slot.snapshot().is_none());
        let owner = std::thread::current().id();
        slot.replace(move || {
            assert_ne!(std::thread::current().id(), owner);
            vec!["first", "second", "third"]
        });
        let old = slot.snapshot().unwrap();
        assert!(Arc::ptr_eq(&old, &slot.snapshot().unwrap()));
        slot.replace(|| vec!["new"]);
        assert_eq!(*slot.snapshot().unwrap(), ["new"]);
        slot.clear();
        assert!(slot.snapshot().is_none());
        assert_eq!(*old, ["first", "second", "third"]);
    }

    #[test]
    fn superseded_request_cannot_publish_or_use_old_resources_after_release() {
        let slot = ReadAhead::new();
        let (started, wait) = mpsc::sync_channel(1);
        let (finish, running) = mpsc::sync_channel(1);
        let (retired, dropped) = mpsc::sync_channel(1);
        struct Result(u32, Option<mpsc::SyncSender<()>>);
        impl Drop for Result {
            fn drop(&mut self) {
                if let Some(sender) = self.1.take() {
                    sender.send(()).unwrap()
                }
            }
        }
        slot.replace(move || {
            started.send(()).unwrap();
            running.recv().unwrap();
            Result(1, Some(retired))
        });
        wait.recv().unwrap();
        slot.replace(|| Result(2, None));
        finish.send(()).unwrap();
        dropped.recv().unwrap();
        assert_eq!(slot.snapshot().unwrap().0, 2);
    }
}
