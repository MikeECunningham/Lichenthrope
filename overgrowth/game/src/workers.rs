//! The long-lived singleton services are not work-stealing tasks. Audio,
//! sockets and the optional test bridge each own one OS thread. A handle
//! is retained even after its thread returns, until joined by the owner.
#![forbid(unsafe_code)]
use std::{
    sync::Mutex,
    thread::{Builder, JoinHandle},
};

pub(crate) static NETWORK: Service = Service::new("Overgrowth transport");
pub(crate) static BRIDGE: Service = Service::new("Overgrowth test bridge");
pub(crate) static AUDIO: Service = Service::new("Overgrowth audio");

pub(crate) struct Service {
    name: &'static str,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Service {
    const fn new(name: &'static str) -> Self {
        Self {
            name,
            worker: Mutex::new(None),
        }
    }

    /// Main-thread lifecycle operations. Never displace a running worker.
    pub(crate) fn start(&self, entry: impl FnOnce() + Send + 'static) -> bool {
        let mut handle = self.worker.lock().unwrap();
        if handle.is_some() {
            return false;
        }
        match Builder::new()
            .name(self.name.into())
            .stack_size(8 * 1024 * 1024)
            .spawn(entry)
        {
            Ok(worker) => {
                *handle = Some(worker);
                true
            }
            Err(error) => {
                eprintln!("Failed to start {} ({error})", self.name);
                false
            }
        }
    }

    pub(crate) fn joinable(&self) -> bool {
        self.worker.lock().unwrap().is_some()
    }

    pub(crate) fn join(&self) -> bool {
        let worker = self.worker.lock().unwrap().take();
        // Never hold a service lock while waiting for another thread.
        if let Some(worker) = worker {
            worker.join().expect("game service worker panicked");
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_start_still_joins_and_can_retry() {
        let worker = Service::new("test");
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(worker.start(move || tx.send(()).unwrap()));
        rx.recv().unwrap();
        assert!(worker.joinable());
        assert!(!worker.start(|| panic!("displaced worker")));
        assert!(worker.join());
        assert!(!worker.joinable());
        assert!(!worker.join());
        assert!(worker.start(|| {}));
        assert!(worker.join());
    }
}
