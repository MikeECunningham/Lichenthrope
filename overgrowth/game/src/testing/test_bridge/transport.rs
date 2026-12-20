// SPDX-License-Identifier: Apache-2.0
//! Newline-delimited test protocol. No game allocations, calls or script
//! objects cross the socket thread boundary. This service is opt-in and local.
use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::Mutex,
    time::Duration,
};

const MAX_COMMAND: usize = 1024 * 1024;
const MAX_PENDING: usize = 512;
const WAIT: Duration = Duration::from_millis(5);

#[derive(Default)]
struct Exchange {
    epoch: u64,
    requests: Vec<Vec<u8>>,
    replies: Vec<Vec<u8>>,
}
static QUEUE: Mutex<Exchange> = Mutex::new(Exchange {
    epoch: 0,
    requests: Vec::new(),
    replies: Vec::new(),
});

fn exchange() -> std::sync::MutexGuard<'static, Exchange> {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner())
}

fn disconnect() {
    let mut q = exchange();
    q.requests.clear();
    q.replies.clear();
    q.epoch = q.epoch.wrapping_add(1);
}

/// Do not hold a lock across a script, level change or engine shutdown.
pub(super) fn pump(mut handle: impl FnMut(&[u8]) -> Vec<u8>) {
    let (epoch, requests) = {
        let mut q = exchange();
        if q.requests.is_empty() {
            return;
        }
        (q.epoch, std::mem::take(&mut q.requests))
    };
    for request in requests {
        let bytes = handle(&request);
        let mut q = exchange();
        if q.epoch != epoch {
            break;
        }
        q.replies.push(bytes);
    }
}

struct Client {
    socket: TcpStream,
    line: Vec<u8>,
}
impl Client {
    fn new(socket: TcpStream) -> io::Result<Self> {
        socket.set_nonblocking(false)?;
        socket.set_read_timeout(Some(WAIT))?;
        socket.set_write_timeout(Some(Duration::from_millis(250)))?;
        socket.set_nodelay(true)?;
        Ok(Self {
            socket,
            line: Vec::new(),
        })
    }
    fn process(&mut self) -> io::Result<bool> {
        let mut chunk = [0; 4096];
        match self.socket.read(&mut chunk) {
            Ok(0) => return Ok(false),
            Ok(n) => {
                for part in chunk[..n].split_inclusive(|&c| c == b'\n') {
                    if self.line.len() + part.len() > MAX_COMMAND {
                        return Ok(false);
                    }
                    if let Some(end) = part.strip_suffix(b"\n") {
                        self.line.extend_from_slice(end);
                        let mut q = exchange();
                        if q.requests.len() >= MAX_PENDING {
                            return Ok(false);
                        }
                        q.requests.push(std::mem::take(&mut self.line));
                    } else {
                        self.line.extend_from_slice(part);
                    }
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut
                        | io::ErrorKind::WouldBlock
                        | io::ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(e),
        }
        let out = std::mem::take(&mut exchange().replies);
        for reply in out {
            self.socket.write_all(&reply)?;
        }
        Ok(true)
    }
}

pub(super) fn serve(port: u16, running: impl Fn() -> bool) -> io::Result<()> {
    let listen = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    listen.set_nonblocking(true)?;
    let mut client = None;
    disconnect();
    while running() {
        match listen.accept() {
            Ok((s, peer)) if client.is_none() && peer.ip().is_loopback() => {
                client = Client::new(s).ok()
            }
            Ok(_) => {}
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(e),
        }
        if let Some(c) = client.as_mut() {
            if !matches!(c.process(), Ok(true)) {
                client = None;
                disconnect();
            }
        } else {
            std::thread::sleep(WAIT);
        }
    }
    disconnect();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_lines_and_late_replies_are_isolated() {
        disconnect();
        let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut stream = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let mut client = Client::new(l.accept().unwrap().0).unwrap();
        stream.write_all(b"hi").unwrap();
        assert!(client.process().unwrap());
        pump(|_| panic!("partial command"));
        stream.write_all(b"!\nbye\n").unwrap();
        assert!(client.process().unwrap());
        let mut lines = Vec::new();
        pump(|p| {
            lines.push(p.to_owned());
            p.to_owned()
        });
        assert_eq!(lines, [b"hi!", b"bye"]);
        assert!(client.process().unwrap());
        let mut got = [0; 6];
        stream.read_exact(&mut got).unwrap();
        assert_eq!(&got, b"hi!bye");
        stream.write_all(b"old\n").unwrap();
        assert!(client.process().unwrap());
        pump(|p| {
            disconnect();
            p.to_owned()
        });
        assert!(exchange().replies.is_empty());
    }
}
