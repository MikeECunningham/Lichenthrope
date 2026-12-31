//! Resource lifetime for one invitation. Waiting for a missing player and
//! waiting for an admitted peer's asset digest must both be cancellable.
use lichenthrope_game::screening::Commands;
use std::{
    io::{self, Read, Write},
    net::{Shutdown, TcpStream},
    time::Duration,
};

// The command protocol only needs ordered bytes and an interruptible read.
// Explicit invitations use TCP. Play/Join use a stream of the lobby QUIC
// connection and never open a second port or require a second password.
pub(super) enum Stream {
    Direct(TcpStream),
    Lobby(Commands),
}
impl From<TcpStream> for Stream {
    fn from(stream: TcpStream) -> Self {
        Self::Direct(stream)
    }
}
impl Stream {
    pub fn try_clone(&self) -> io::Result<Self> {
        match self {
            Self::Direct(s) => s.try_clone().map(Self::Direct),
            Self::Lobby(s) => Ok(Self::Lobby(s.clone())),
        }
    }
    pub fn set_read_timeout(&mut self, duration: Option<Duration>) -> io::Result<()> {
        match self {
            Self::Direct(s) => s.set_read_timeout(duration),
            Self::Lobby(s) => Ok(s.set_read_timeout(duration)),
        }
    }
    pub fn set_write_timeout(&mut self, duration: Option<Duration>) -> io::Result<()> {
        match self {
            Self::Direct(s) => s.set_write_timeout(duration),
            Self::Lobby(s) => Ok(s.set_write_timeout(duration)),
        }
    }
    pub fn shutdown(&self) {
        match self {
            Self::Direct(s) => {
                let _ = s.shutdown(Shutdown::Both);
            }
            Self::Lobby(s) => s.cancel(),
        }
    }
}
impl Read for Stream {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Direct(s) => s.read(dst),
            Self::Lobby(s) => s.read(dst),
        }
    }
}
impl Write for Stream {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        match self {
            Self::Direct(s) => s.write(data),
            Self::Lobby(s) => s.write(data),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Direct(s) => s.flush(),
            Self::Lobby(s) => s.flush(),
        }
    }
}
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU8, Ordering},
};

#[derive(Default)]
pub(crate) struct Attempt {
    stop: AtomicBool,
    admitted: AtomicU8,
    sockets: Mutex<Vec<Stream>>,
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
            socket.shutdown();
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
        stream: impl Into<Stream>,
        authenticate: impl FnOnce(Stream) -> Result<T, String>,
    ) -> Result<T, String> {
        let stream = stream.into();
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
