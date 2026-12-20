//! Resource lifetime for one invitation. Waiting for a missing player and
//! waiting for an admitted peer's asset digest must both be cancellable.
use std::net::{Shutdown, TcpStream};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU8, Ordering},
};

#[derive(Default)]
pub(crate) struct Attempt {
    stop: AtomicBool,
    admitted: AtomicU8,
    sockets: Mutex<Vec<TcpStream>>,
}

impl Attempt {
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Release);
        for socket in self
            .sockets
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
        {
            let _ = socket.shutdown(Shutdown::Both);
        }
    }
    pub fn check(&self) -> Result<(), String> {
        if self.stop.load(Ordering::Acquire) {
            Err("Connection cancelled.".into())
        } else {
            Ok(())
        }
    }
    /// Admission is serial for one invitation. Register the candidate before
    /// any blocking reads, without counting it as an authenticated guest.
    pub(super) fn admit<T>(
        &self,
        stream: TcpStream,
        authenticate: impl FnOnce(TcpStream) -> Result<T, String>,
    ) -> Result<T, String> {
        {
            let mut sockets = self.sockets.lock().unwrap_or_else(|e| e.into_inner());
            self.check()?;
            sockets.push(stream.try_clone().map_err(super::describe)?);
        }
        let result = authenticate(stream);
        let mut sockets = self.sockets.lock().unwrap_or_else(|e| e.into_inner());
        self.check()?;
        if result.is_err() {
            sockets.pop();
        } else {
            self.admitted.fetch_add(1, Ordering::Release);
        }
        result
    }
    pub fn admitted(&self) -> u8 {
        self.admitted.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::Read,
        net::TcpListener,
        sync::{Arc, mpsc},
    };

    #[test]
    fn refused_candidates_do_not_count_or_keep_sockets_open() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut guest = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let attempt = Attempt::default();
        let accepted = listener.accept().unwrap().0;
        let result: Result<(), String> = attempt.admit(accepted, |_| Err("mismatched code".into()));
        assert!(result.is_err());
        assert_eq!(attempt.admitted(), 0);
        assert!(attempt.sockets.lock().unwrap().is_empty());
        assert_eq!(guest.read(&mut [0]).unwrap(), 0);
    }

    #[test]
    fn cancel_interrupts_a_candidate_before_authentication() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let _guest = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let attempt = Arc::new(Attempt::default());
        let accepted = listener.accept().unwrap().0;
        let pending = Arc::clone(&attempt);
        let (tx, rx) = mpsc::channel();
        let joining = std::thread::spawn(move || {
            pending.admit(accepted, |mut s| {
                s.set_read_timeout(Some(std::time::Duration::from_secs(3)))
                    .unwrap();
                tx.send(()).unwrap();
                s.read_exact(&mut [0]).map_err(|e| e.to_string())
            })
        });
        rx.recv().unwrap();
        attempt.cancel();
        assert_eq!(
            joining.join().unwrap(),
            Err("Connection cancelled.".to_owned())
        );
        assert_eq!(attempt.admitted(), 0);
    }
}
