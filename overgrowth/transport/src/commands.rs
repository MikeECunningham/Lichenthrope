// SPDX-License-Identifier: Apache-2.0
//! A match uses its own bidirectional QUIC stream on the authenticated
//! lobby connection. Only the host opens it. A clean end or a cancelled
//! handshake must leave the control stream usable for the next match.
use quinn::{Connection, ConnectionError, RecvStream, SendStream};
use std::{
    future::Future,
    io::{self, Read, Write},
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
    time::Duration,
};
use tokio::{runtime::Handle, sync::watch};

struct Lane {
    runtime: Handle,
    input: Mutex<RecvStream>,
    output: Mutex<SendStream>,
    cancel: watch::Sender<bool>,
}

/// Clones share cancellation, with independent locks for each direction.
/// All blocking operations are confined to the existing command workers.
#[derive(Clone)]
pub struct Commands {
    lane: Arc<Lane>,
    read_timeout: Option<Duration>,
    write_timeout: Option<Duration>,
}

impl Commands {
    pub(super) fn poll(
        runtime: &Handle,
        connection: &Connection,
        host: bool,
    ) -> io::Result<Option<Self>> {
        // The menu polls once per frame. Quic stream admission is cancel
        // safe and never waits here, even if the previous match is closing.
        fn once(
            f: impl Future<Output = Result<(SendStream, RecvStream), ConnectionError>>,
        ) -> Poll<Result<(SendStream, RecvStream), ConnectionError>> {
            std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop()))
        }
        let next = if host {
            once(connection.open_bi())
        } else {
            once(connection.accept_bi())
        };
        let Poll::Ready(pair) = next else {
            return Ok(None);
        };
        let (out, input) = pair.map_err(io::Error::other)?;
        out.set_priority(10).map_err(io::Error::other)?;
        Ok(Some(Self {
            lane: Arc::new(Lane {
                runtime: runtime.clone(),
                input: Mutex::new(input),
                output: Mutex::new(out),
                cancel: watch::channel(false).0,
            }),
            read_timeout: None,
            write_timeout: None,
        }))
    }

    pub fn cancel(&self) {
        self.lane.cancel.send_replace(true);
    }

    pub fn cancelled(&self) -> bool {
        *self.lane.cancel.borrow()
    }

    pub fn set_read_timeout(&mut self, wait: Option<Duration>) {
        self.read_timeout = wait;
    }

    pub fn set_write_timeout(&mut self, wait: Option<Duration>) {
        self.write_timeout = wait;
    }

    fn wait<T>(
        &self,
        wait: Option<Duration>,
        op: impl Future<Output = io::Result<T>>,
    ) -> io::Result<T> {
        let mut cancelled = self.lane.cancel.subscribe();
        if *cancelled.borrow() {
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        // Most reads (header/body/tag) complete without entering Tokio.
        let mut op = std::pin::pin!(op);
        if let Poll::Ready(r) = op.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            return r;
        }
        self.lane.runtime.block_on(async {
            let operation = async {
                match wait {
                    Some(limit) => tokio::time::timeout(limit, op)
                        .await
                        .map_err(|_| io::ErrorKind::TimedOut)?,
                    None => op.await,
                }
            };
            tokio::select! {
                biased;
                _ = cancelled.changed() => Err(io::ErrorKind::ConnectionAborted.into()),
                result = operation => result,
            }
        })
    }
}

impl Read for Commands {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let mut input = self
            .lane
            .input
            .lock()
            .map_err(|_| io::ErrorKind::BrokenPipe)?;
        self.wait(self.read_timeout, async {
            Ok(input
                .read(bytes)
                .await
                .map_err(io::Error::other)?
                .unwrap_or(0))
        })
    }
}

impl Write for Commands {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut output = self
            .lane
            .output
            .lock()
            .map_err(|_| io::ErrorKind::BrokenPipe)?;
        self.wait(self.write_timeout, async {
            output.write(bytes).await.map_err(io::Error::other)
        })
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
