// SPDX-License-Identifier: Apache-2.0
//! Direct lobby transport shared by the host browser, pregame handoff
//! and game sessions. No game thread calls block waiting for network I/O.
#![forbid(unsafe_code)]

mod commands;
pub use commands::Commands;
mod identity;
mod session;
#[cfg(windows)]
mod windows;

pub use bytes::Bytes;
use quinn::{Connection, Endpoint};
pub use session::{Channel, Peer, Traffic};
use std::{
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::{Arc, RwLock},
    time::Duration,
};
use tokio::{
    runtime::{Builder, Runtime},
    sync::{Semaphore, mpsc, oneshot, watch},
    time::timeout,
};

const MAX_PENDING: usize = 64;
const HANDSHAKE: Duration = Duration::from_secs(15);
const GREETING_LIMIT: usize = 2048;
const MIGRATION_LIMIT: usize = 4096;
const GAME: u8 = 1;
const QUERY: u8 = 2;
const HANDOFF: u8 = 3;

type Reply = Result<Peer, String>;
/// Supply a snapshot of the most recently published version challenge.
/// Called off-thread without borrowing any game state.
pub type Greeting = fn() -> Vec<u8>;

/// An asynchronous dial. The receiver cancels its own handshake on drop.
pub struct Dial(oneshot::Receiver<Reply>);
impl Dial {
    pub fn poll(&mut self) -> Option<Reply> {
        use oneshot::error::TryRecvError;
        match self.0.try_recv() {
            Ok(v) => Some(v),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Closed) => Some(Err("connection cancelled".into())),
        }
    }
}

#[derive(Clone)]
enum Service {
    Lobby(Greeting),
    Migration {
        token: Bytes,
        reply: watch::Receiver<Bytes>,
    },
    Closed,
}
type ServiceState = Arc<RwLock<Service>>;

pub struct Listener {
    endpoint: Endpoint,
    incoming: mpsc::Receiver<Peer>,
    service: ServiceState,
    // An authenticated observer must outlive the change of service. Once
    // promoted, no new observer can subscribe with the earlier token.
    progress: Option<watch::Sender<Bytes>>,
    task: tokio::task::JoinHandle<()>,
    // Dropping this wakes the drain task even when a promoted listener
    // is no longer present in the game's socket table.
    _retired: oneshot::Sender<()>,
}
impl Listener {
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.endpoint.local_addr()
    }
    pub fn accept(&mut self) -> Option<Peer> {
        self.incoming.try_recv().ok()
    }
    pub fn promote(&mut self, greeting: Greeting) {
        *self.service.write().unwrap() = Service::Lobby(greeting);
    }
    pub fn set_reply(&self, value: &[u8]) {
        if !value.is_empty()
            && value.len() <= MIGRATION_LIMIT
            && let Some(progress) = &self.progress
        {
            progress.send_if_modified(|old| {
                if old.as_ref() == value {
                    return false;
                }
                *old = Bytes::copy_from_slice(value);
                true
            });
        }
    }
    /// End existing handoff observations without disturbing game sessions.
    pub fn finish_handoff(&mut self) {
        self.progress = None;
    }
}
impl Drop for Listener {
    fn drop(&mut self) {
        *self.service.write().unwrap() = Service::Closed;
        self.task.abort();
        // Existing connections survive a lobby closing to newcomers.
        self.endpoint.set_server_config(None);
    }
}

#[derive(Debug)]
pub enum Purpose {
    Game,
    Probe,
    Handoff(Vec<u8>),
}

/// All tasks hold only Quinn handles, bounded channels and owned buffers.
/// A single I/O worker services even a full lobby. No Tokio pools during
/// offline play. Keep endpoints until the last session finishes.
pub struct Network {
    v4: Option<Endpoint>,
    v6: Option<Endpoint>,
    identity: Option<identity::Host>,
    trust: identity::Trust,
    retiring: tokio::task::JoinSet<()>,
    executor: Runtime,
}
impl Network {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            retiring: tokio::task::JoinSet::new(),
            executor: Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .thread_name("Lobby transport")
                .build()?,
            v4: None,
            v6: None,
            identity: None,
            trust: identity::Trust::default(),
        })
    }
    fn bind(&mut self, address: SocketAddr, service: Service) -> io::Result<Listener> {
        let _runtime = self.executor.enter();
        if self.identity.is_none() {
            self.identity = Some(identity::Host::new()?);
        }
        let config = self.identity.as_ref().unwrap().config();
        #[cfg(windows)]
        let endpoint = windows::endpoint(address, Some(config))?;
        #[cfg(not(windows))]
        let endpoint = Endpoint::server(config, address)?;
        let service = Arc::new(RwLock::new(service));
        let (tx, incoming) = mpsc::channel(MAX_PENDING);
        let task = tokio::spawn(listen(endpoint.clone(), service.clone(), tx));
        // Closing a listener must leave accepted players connected. Let the
        // endpoint drain on its own worker until the last player also leaves.
        let (signal, retired) = oneshot::channel();
        let socket = endpoint.clone();
        while self.retiring.try_join_next().is_some() {}
        self.retiring.spawn(async move {
            let _ = retired.await;
            socket.wait_idle().await;
        });
        Ok(Listener {
            _retired: signal,
            endpoint,
            incoming,
            service,
            progress: None,
            task,
        })
    }
    /// Bind before leaving a running offline game. Until promoted, this
    /// endpoint accepts no game, directory or migration requests.
    pub fn reserve(&mut self, address: SocketAddr) -> io::Result<Listener> {
        self.bind(address, Service::Closed)
    }
    pub fn listen(&mut self, address: SocketAddr, greeting: Greeting) -> io::Result<Listener> {
        self.bind(address, Service::Lobby(greeting))
    }
    pub fn prepare(&mut self, address: SocketAddr, token: &[u8]) -> io::Result<Listener> {
        check_token(token)?;
        let (progress, reply) = watch::channel(Bytes::from_static(b"ready"));
        let mut listener = self.bind(
            address,
            Service::Migration {
                token: Bytes::copy_from_slice(token),
                reply,
            },
        )?;
        listener.progress = Some(progress);
        Ok(listener)
    }
    pub fn connect(
        &mut self,
        address: SocketAddr,
        purpose: Purpose,
        duration: Duration,
    ) -> io::Result<Dial> {
        if let Purpose::Handoff(key) = &purpose {
            check_token(key)?;
        }
        let _runtime = self.executor.enter();
        let (endpoint, any) = match address.ip() {
            IpAddr::V4(_) => (&mut self.v4, IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
            IpAddr::V6(_) => (&mut self.v6, IpAddr::V6(Ipv6Addr::UNSPECIFIED)),
        };
        if endpoint.is_none() {
            let local = SocketAddr::new(any, 0);
            #[cfg(windows)]
            let socket = windows::endpoint(local, None)?;
            #[cfg(not(windows))]
            let socket = Endpoint::client(local)?;
            *endpoint = Some(socket);
        }
        let quic = self.trust.client(address)?;
        let connecting = endpoint
            .as_ref()
            .unwrap()
            .connect_with(quic, address, identity::SERVER_NAME)
            .map_err(io::Error::other)?;
        let trust = self.trust.clone();
        let (mut tx, rx) = oneshot::channel();
        tokio::spawn(async move {
            let establish = async move {
                let connection = connecting.await.map_err(|e| e.to_string())?;
                trust
                    .remember(address, &connection)
                    .map_err(|e| e.to_string())?;
                dial(connection, purpose).await.map_err(|e| e.to_string())
            };
            tokio::select! {
                _=tx.closed()=>{},
                result=timeout(duration,establish)=>{
                    let _=tx.send(result.unwrap_or_else(|_|Err("connection timed out".into())));
                }
            }
        });
        Ok(Dial(rx))
    }
}

impl Drop for Network {
    fn drop(&mut self) {
        // Connection::close queues the final datagram. Destroying the runtime
        // immediately leaves remote players waiting for the idle timeout.
        // Only session teardown can wait here, never the packet or frame loop.
        let Self {
            v4,
            v6,
            retiring,
            executor,
            ..
        } = self;
        executor.block_on(async {
            let drain = async {
                for endpoint in v4.iter().chain(v6.iter()) {
                    endpoint.wait_idle().await;
                }
                while retiring.join_next().await.is_some() {}
            };
            let _ = timeout(Duration::from_millis(200), drain).await;
        });
    }
}

fn check_token(token: &[u8]) -> io::Result<()> {
    if token.is_empty() || token.len() > MIGRATION_LIMIT {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(())
}

async fn dial(conn: Connection, purpose: Purpose) -> io::Result<Peer> {
    let (mut tx, rx) = conn.open_bi().await?;
    match purpose {
        Purpose::Game => tx.write_all(&[GAME]).await?,
        Purpose::Probe => tx.write_all(&[QUERY]).await?,
        Purpose::Handoff(key) => {
            tx.write_all(&[HANDOFF]).await?;
            session::write(&mut tx, &key).await?
        }
    }
    Ok(Peer::open(conn, tx, rx, None))
}

async fn listen(endpoint: Endpoint, service: ServiceState, clients: mpsc::Sender<Peer>) {
    let capacity = Arc::new(Semaphore::new(MAX_PENDING));
    while let Some(incoming) = endpoint.accept().await {
        let Ok(slot) = capacity.clone().try_acquire_owned() else {
            incoming.refuse();
            continue;
        };
        if !incoming.remote_address_validated() && incoming.may_retry() {
            let _ = incoming.retry();
            continue;
        }
        let service = service.clone();
        let clients = clients.clone();
        tokio::spawn(async move {
            let auth = async {
                let conn = incoming.await?;
                accept(conn, service, clients, slot).await
            };
            let _ = timeout(HANDSHAKE, auth).await;
        });
    }
}

async fn accept(
    conn: Connection,
    service: ServiceState,
    clients: mpsc::Sender<Peer>,
    slot: tokio::sync::OwnedSemaphorePermit,
) -> io::Result<()> {
    let (mut tx, mut rx) = conn.accept_bi().await?;
    let mut request = [0];
    rx.read_exact(&mut request)
        .await
        .map_err(io::Error::other)?;
    let snapshot = service.read().unwrap().clone();
    match (request[0], snapshot) {
        (GAME | QUERY, Service::Lobby(greeting)) => {
            let bytes = greeting();
            if bytes.is_empty() || bytes.len() > GREETING_LIMIT {
                return Err(io::ErrorKind::InvalidData.into());
            }
            session::write(&mut tx, &bytes).await?;
            if request[0] == QUERY {
                tx.finish().map_err(io::Error::other)?;
                let _ = tx.stopped().await;
                return Ok(());
            }
            // Do not allocate a player ID for an availability probe, idle
            // connection or client that never answers the version challenge.
            let first = session::read(&mut rx, session::MAX_PACKET).await?;
            if matches!(*service.read().unwrap(), Service::Lobby(_)) {
                let peer = Peer::open(conn, tx, rx, Some(first));
                let _ = clients.try_send(peer);
            }
        }
        (HANDOFF, Service::Migration { token, mut reply }) => {
            if session::read(&mut rx, MIGRATION_LIMIT).await? != token {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            // Keep the concurrency permit, but only the initial challenge
            // has a deadline. A slow transfer may outlive that deadline.
            tokio::spawn(async move {
                let _slot = slot;
                // QUIC streams are reliable. Send the latest state once per
                // change, without polling or retaining an authorization token.
                loop {
                    let value = reply.borrow_and_update().clone();
                    if !matches!(
                        timeout(HANDSHAKE, session::write(&mut tx, &value)).await,
                        Ok(Ok(()))
                    ) {
                        break;
                    }
                    tokio::select! {
                        _ = conn.closed() => break,
                        result = reply.changed() => if result.is_err() { break; },
                    }
                }
            });
        }
        _ => {
            conn.close(1001u32.into(), b"unavailable");
        }
    }
    Ok(())
}
