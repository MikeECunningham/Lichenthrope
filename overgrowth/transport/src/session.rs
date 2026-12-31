// SPDX-License-Identifier: Apache-2.0
//! Ordered messages use one bidirectional stream. Transient traffic travels
//! by QUIC datagram. Snapshots larger than the path MTU get a separate,
//! low-priority stream; they cannot hold up a control message.
mod control;
use bytes::Bytes;
use control::Control;
use quinn::{Connection, ConnectionError, ConnectionStats, RecvStream, SendStream};
use std::{
    io,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc};

pub(super) const MAX_PACKET: usize = 4 << 20;
const BUDGET: usize = 8 << 20;
const INBOX_MESSAGES: usize = 512;
pub(super) const DATAGRAM_BUDGET: usize = 128 << 10;

#[derive(Clone, Copy, Debug)]
pub enum Channel {
    Reliable,
    Realtime,
    Sound,
}

pub(super) async fn write(tx: &mut SendStream, bytes: &[u8]) -> io::Result<()> {
    if !(1..=MAX_PACKET).contains(&bytes.len()) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    tx.write_all(&(bytes.len() as u32).to_be_bytes()).await?;
    tx.write_all(bytes).await?;
    Ok(())
}
pub(super) async fn read(rx: &mut RecvStream, limit: usize) -> io::Result<Bytes> {
    let mut header = [0; 4];
    rx.read_exact(&mut header).await.map_err(io::Error::other)?;
    let n = u32::from_be_bytes(header) as usize;
    if !(1..=limit).contains(&n) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut data = vec![0; n];
    rx.read_exact(&mut data).await.map_err(io::Error::other)?;
    Ok(data.into())
}

struct Packet {
    bytes: Bytes,
    _reservation: OwnedSemaphorePermit,
}
impl Packet {
    fn reserve(bytes: Bytes, budget: &Arc<Semaphore>) -> Option<Self> {
        let permit = budget
            .clone()
            .try_acquire_many_owned(bytes.len() as u32)
            .ok()?;
        Some(Self {
            bytes,
            _reservation: permit,
        })
    }
}
async fn write_queue(mut stream: SendStream, mut data: mpsc::Receiver<Packet>) -> io::Result<()> {
    while let Some(packet) = data.recv().await {
        write(&mut stream, &packet.bytes).await?;
    }
    Ok(())
}
async fn read_queue(
    mut stream: RecvStream,
    tx: &mpsc::Sender<Packet>,
    budget: &Arc<Semaphore>,
) -> io::Result<()> {
    loop {
        let bytes = read(&mut stream, MAX_PACKET).await?;
        let permit = budget
            .clone()
            .acquire_many_owned(bytes.len() as u32)
            .await
            .map_err(io::Error::other)?;
        tx.send(Packet {
            bytes,
            _reservation: permit,
        })
        .await
        .map_err(io::Error::other)?;
    }
}

async fn receive_datagrams(
    conn: &Connection,
    tx: &mpsc::Sender<Packet>,
    budget: &Arc<Semaphore>,
) -> io::Result<()> {
    loop {
        let bytes = conn.read_datagram().await?;
        if !bytes.is_empty()
            && let Some(packet) = Packet::reserve(bytes, budget)
        {
            let _ = tx.try_send(packet);
        }
    }
}
async fn run(
    conn: Connection,
    (tx, rx): (SendStream, RecvStream),
    control: Arc<Control>,
    snapshots: mpsc::Receiver<Packet>,
    received: mpsc::Sender<Packet>,
    budget: Arc<Semaphore>,
) {
    let send_large = async {
        let stream = conn.open_uni().await?;
        stream.set_priority(-1).map_err(io::Error::other)?;
        write_queue(stream, snapshots).await
    };
    let read_large = async {
        let stream = conn.accept_uni().await?;
        read_queue(stream, &received, &budget).await
    };
    // Select complete pumps, never a half-read frame. Only connection close
    // or a fatal protocol error may cancel an in-flight reliable message.
    tokio::select! {
        _=conn.closed()=>{},
        _=control.send(tx)=>{},
        _=read_queue(rx,&received,&budget)=>{},
        _=send_large=>{},
        _=read_large=>{},
        _=receive_datagrams(&conn,&received,&budget)=>{},
    }
    if conn.close_reason().is_none() {
        conn.close(1001u32.into(), b"closed");
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Traffic {
    pub ping_ms: i32,
    pub quality: f32,
    pub outgoing_packets: f32,
    pub outgoing_bytes: f32,
    pub incoming_packets: f32,
    pub incoming_bytes: f32,
    pub send_rate: i32,
    pub pending_reliable: i32,
    pub pending_unreliable: i32,
    pub queue_micros: i64,
}

pub struct Peer {
    runtime: tokio::runtime::Handle,
    connection: Connection,
    received: mpsc::Receiver<Packet>,
    control: Arc<Control>,
    snapshots: mpsc::Sender<Packet>,
    bulk: Arc<Semaphore>,
    start: Instant,
    previous: ConnectionStats,
    rates: Traffic,
}
impl Peer {
    pub(super) fn open(
        connection: Connection,
        tx: SendStream,
        rx: RecvStream,
        first: Option<Bytes>,
    ) -> Self {
        let budget = Arc::new(Semaphore::new(BUDGET));
        let control = Arc::new(Control::default());
        let (snapshots, large) = mpsc::channel(16);
        let (packets, received) = mpsc::channel(INBOX_MESSAGES);
        if let Some(data) = first {
            packets
                .try_send(Packet::reserve(data, &budget).unwrap())
                .unwrap();
        }
        let previous = connection.stats();
        tokio::spawn(run(
            connection.clone(),
            (tx, rx),
            control.clone(),
            large,
            packets,
            budget,
        ));
        Self {
            runtime: tokio::runtime::Handle::current(),
            connection,
            received,
            control,
            snapshots,
            bulk: Arc::new(Semaphore::new(BUDGET)),
            start: Instant::now(),
            previous,
            rates: Traffic {
                quality: 1.,
                ..Default::default()
            },
        }
    }
    /// The lobby calls this on the host only at Start and on a guest while waiting.
    pub fn commands(&self, host: bool) -> io::Result<Option<crate::Commands>> {
        crate::Commands::poll(&self.runtime, &self.connection, host)
    }

    pub fn address(&self) -> SocketAddr {
        self.connection.remote_address()
    }
    pub fn close(&self, reason: u32) {
        if self.connection.close_reason().is_none() {
            self.connection.close(reason.into(), b"leaving");
        }
    }
    pub fn send(&self, bytes: &[u8], reliable: bool) -> bool {
        self.send_on(
            bytes,
            if reliable {
                Channel::Reliable
            } else {
                Channel::Realtime
            },
        )
    }

    /// Quinn schedules writes immediately. Never let optional sound effects
    /// evict a whole queue of pose updates, or old snapshots prevent reliable
    /// state from being queued.
    pub fn send_on(&self, bytes: &[u8], channel: Channel) -> bool {
        if matches!(channel, Channel::Sound)
            && self.connection.datagram_send_buffer_space() < DATAGRAM_BUDGET * 3 / 4
        {
            return false;
        }

        if bytes.is_empty() || bytes.len() > MAX_PACKET {
            return false;
        }
        if matches!(channel, Channel::Reliable) {
            if self.connection.close_reason().is_some() {
                return false;
            }
            if self.control.push(bytes) {
                return true;
            }
            // A stalled receiver may exhaust the byte budget. Never drop
            // one reliable change while letting later mutations through.
            eprintln!(
                "Closing slow session with {} reliable bytes pending",
                self.control.pending()
            );
            self.connection.close(1001u32.into(), b"control backlog");
            return false;
        }
        if self
            .connection
            .max_datagram_size()
            .is_some_and(|n| bytes.len() <= n)
        {
            return self
                .connection
                .send_datagram(Bytes::copy_from_slice(bytes))
                .is_ok();
        }
        if matches!(channel, Channel::Sound) {
            return false;
        }
        self.bulk
            .clone()
            .try_acquire_many_owned(bytes.len() as u32)
            .ok()
            .is_some_and(|permit| {
                self.snapshots
                    .try_send(Packet {
                        bytes: Bytes::copy_from_slice(bytes),
                        _reservation: permit,
                    })
                    .is_ok()
            })
    }
    pub fn receive(&mut self) -> Option<Bytes> {
        self.received.try_recv().ok().map(|packet| packet.bytes)
    }
    pub fn reason(&self) -> Option<(bool, i32)> {
        if !self.received.is_empty() {
            return None;
        }
        self.connection.close_reason().map(|e| match e {
            ConnectionError::ApplicationClosed(r) => (
                true,
                i32::try_from(r.error_code.into_inner()).unwrap_or(1001),
            ),
            ConnectionError::ConnectionClosed(_) => (true, 1001),
            _ => (false, 1001),
        })
    }
    pub fn ping_ms(&self) -> i32 {
        self.connection.rtt().as_millis().min(i32::MAX as u128) as i32
    }
    pub fn traffic(&mut self) -> Traffic {
        let now = Instant::now();
        let elapsed = now.duration_since(self.start);
        let r = &mut self.rates;
        r.ping_ms = self.connection.rtt().as_millis().min(i32::MAX as u128) as i32;
        r.pending_reliable = self.control.pending() as i32;
        r.pending_unreliable =
            (DATAGRAM_BUDGET.saturating_sub(self.connection.datagram_send_buffer_space()) + BUDGET
                - self.bulk.available_permits()) as i32;
        if elapsed >= Duration::from_millis(250) {
            let stats = self.connection.stats();
            let per_second =
                |current: u64, old: u64| current.saturating_sub(old) as f32 / elapsed.as_secs_f32();
            let prev = &self.previous;
            r.outgoing_packets = per_second(stats.udp_tx.datagrams, prev.udp_tx.datagrams);
            r.outgoing_bytes = per_second(stats.udp_tx.bytes, prev.udp_tx.bytes);
            r.incoming_packets = per_second(stats.udp_rx.datagrams, prev.udp_rx.datagrams);
            r.incoming_bytes = per_second(stats.udp_rx.bytes, prev.udp_rx.bytes);
            let loss = stats
                .path
                .lost_packets
                .saturating_sub(prev.path.lost_packets);
            let sent = stats
                .path
                .sent_packets
                .saturating_sub(prev.path.sent_packets);
            r.quality = 1. - (loss as f32 / sent.max(1) as f32).min(1.);
            r.send_rate =
                (stats.path.cwnd as f32 / self.connection.rtt().as_secs_f32().max(0.001)) as i32;
            self.previous = stats;
            self.start = now;
        }
        r.queue_micros = i64::from(r.pending_reliable) * 1_000_000 / i64::from(r.send_rate.max(1));
        *r
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        self.close(1001);
    }
}
