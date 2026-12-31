//! A late connection consumes the confirmed command prefix, then the same
//! input rows as the current party. It cannot stall the relay while it loads.
//! Only after matching a new heartbeat may it become a sender at a barrier.
use super::*;
use crate::chronicle::{
    Reader, arrivals,
    resume::{Offer, Point, Transfer},
};
use lichenthrope_game::{screening::Commands, timeline::Arrival};

// Extra send-ahead is bounded, even if a guest stops reading while loading.
const PIPELINE: usize = 240;
const LEAD: u64 = 36;
const BYTES: u64 = 16 * 1024 * 1024;

struct Feed {
    first: u64,
    tx: mpsc::Sender<Option<Row>>,
    cancel: Option<Commands>,
    progress: Arc<Progress>,
    result: Receiver<(u64, Peer, u32)>,
    seats: Vec<Arrival>,
    queued: u64,
}
impl Drop for Feed {
    fn drop(&mut self) {
        // A full backlog, a map change or a failed barrier must wake
        // the worker even while it's blocked on guest progress.
        if let Some(stream) = self.cancel.take() {
            stream.cancel();
        }
    }
}

#[derive(Default)]
struct Progress {
    next: AtomicU64,
    consumed: AtomicU64,
    checked: AtomicU64,
}

#[derive(Clone)]
struct Row {
    tick: u64,
    packet: Packet,
}
impl Row {
    fn size(&self) -> u64 {
        self.packet
            .delta
            .iter()
            .map(|c| c.0.1.len() as u64 + 64)
            .sum::<u64>()
            + 64
    }
}
#[derive(Default)]
pub(super) struct Relay {
    recent: VecDeque<Row>,
    feed: Option<Feed>,
}
pub(super) struct Requests(SyncSender<Feed>);
pub(super) struct Inbox(Receiver<Feed>);
pub(super) fn channel() -> (Requests, Inbox) {
    let (tx, rx) = mpsc::sync_channel(1);
    (Requests(tx), Inbox(rx))
}

impl Feed {
    fn send(&mut self, row: &Row) -> bool {
        if row.tick < self.first {
            return true;
        }
        self.queued += row.size();
        self.queued - self.progress.consumed.load(Ordering::Acquire) <= BYTES
            && self.tx.send(Some(row.clone())).is_ok()
    }
    fn ready(&self, tick: u64) -> bool {
        let next = self.progress.next.load(Ordering::Acquire);
        let checked = self.progress.checked.load(Ordering::Acquire);
        checked != 0
            && tick.saturating_sub(checked) <= PERIOD + LEAD
            && tick.saturating_sub(next) <= LEAD
    }
}

impl Relay {
    pub(super) fn begin(
        &mut self,
        requests: &Inbox,
        tick: u64,
        delay: u64,
        peers: &mut Vec<Peer>,
    ) -> Vec<Change> {
        if let Ok(mut feed) = requests.0.try_recv() {
            if self.recent.front().is_none_or(|f| f.tick <= feed.first)
                && self.recent.iter().all(|row| feed.send(row))
            {
                self.feed = Some(feed);
            }
        }
        if !heartbeat(tick + delay, u64::MAX) || !self.feed.as_ref().is_some_and(|f| f.ready(tick))
        {
            return vec![];
        }
        // A final bounded acknowledgement transfers ownership of the codecs
        // intact. No sequence reset and no new connection at the cutover.
        let mut f = self.feed.take().unwrap();
        if f.tx.send(None).is_ok()
            && let Ok((at, peer, assist)) = f.result.recv_timeout(Duration::from_secs(2))
            && at == tick
        {
            f.cancel.take();
            peers.push(peer);
            for (n, row) in f.seats.iter_mut().enumerate() {
                row.ledge_assist = assist & (1 << n) != 0;
            }
            return f.seats.iter().map(arrivals::command).collect();
        }
        vec![]
    }
    pub(super) fn remember(&mut self, tick: u64, mut delta: Vec<Change>, reply: &Packet) {
        if reply.boundary().ok().flatten().is_some() {
            *self = Self::default();
            return;
        }
        if Pulse::read(reply).ok().flatten().is_some() {
            return;
        }
        delta.extend_from_slice(&reply.delta);
        // A past pause affected only the wall clock. Do not pause a
        // newcomer for an exchange that finished before they joined.
        delta.retain(|c| c.0.1 != super::super::pause::REQUEST);
        let row = Row {
            tick,
            packet: Packet {
                delta,
                checksum: reply.checksum,
            },
        };
        if self.feed.as_mut().is_some_and(|f| !f.send(&row)) {
            self.feed = None;
        }
        if self.recent.len() == QUEUE * 2 {
            self.recent.pop_front();
        }
        self.recent.push_back(row);
    }
}

impl Transport {
    pub(in crate::chronicle::link) fn catch_up(
        &mut self,
        commands: Commands,
        mut reader: Reader,
        seats: Vec<Arrival>,
        origin: u64,
        hello: [u8; HELLO],
        chapter: Option<[u8; 32]>,
    ) -> Result<thread::JoinHandle<Result<(), String>>, String> {
        let point = Point::for_reader(&reader).ok_or("No live command history.")?;
        let delay = u64::from(hello[13]);
        let first = point
            .ticks
            .checked_sub(origin + delay)
            .ok_or("The match is still starting.")?;
        // Bound the backlog by bytes in Feed::send. Long runs of unchanged
        // inputs need very little space, and a cold guest may need minutes.
        let (tx, rx) = mpsc::channel();
        let (finished, result) = mpsc::sync_channel(1);
        let progress = Arc::<Progress>::default();
        let n = seats.len();
        let feed = Feed {
            tx,
            first,
            cancel: Some(commands.clone()),
            progress: progress.clone(),
            result,
            seats,
            queued: 0,
        };
        self.requests
            .0
            .try_send(feed)
            .map_err(|_| "Another connection is catching up.")?;
        self.sockets
            .retain(|s| !matches!(s, Stream::Lobby(c) if c.cancelled()));
        self.sockets.push(Stream::Lobby(commands.clone()));
        thread::Builder::new()
            .name("match catch-up".into())
            .spawn(move || {
                let attempt = Attempt::default();
                let (mut peer, _) =
                    handshake(Stream::Lobby(commands), "", &hello, true, point.players)?;
                if peer.seats.count as usize != n || peer.seats.end() > MAX_PLAYERS {
                    return Err("Joining controllers changed.".into());
                }
                peer.tx
                    .send_setup(&mut peer.stream, &peer.seats.assignment(peer.seats.end()))
                    .map_err(describe)?;
                peer.send_part(
                    &serde_json::to_vec(&Offer::Join { point, origin })
                        .map_err(|e| e.to_string())?,
                )?;
                let request = peer.receive_part()?;
                if request != b"ready" {
                    let scope = if Some(point.header) == chapter {
                        Transfer::Live
                    } else {
                        Transfer::Initial
                    };
                    history::serve(&mut peer, &request, &mut reader, point, scope, &attempt)?;
                }
                let env = reader.header.recorded_environment()?;
                let incoming = peer.rx.receive_setup(&mut peer.stream).map_err(describe)?;
                let assist = env.arriving_assist(&incoming)?;
                peer.tx
                    .send_setup(&mut peer.stream, &env.offer())
                    .map_err(describe)?;
                // A first-time guest can need longer than a normal input timeout.
                // Closing the feed interrupts this wait. Progress here never
                // grants a seat, the live checksum still has to match.
                let mut loaded = 0;
                while loaded < point.ticks {
                    let msg = peer.rx.read(&mut peer.stream, true).map_err(describe)?;
                    loaded = msg.loaded(loaded, point.ticks)?;
                }
                // Do not pay one network round trip per tick during catch-up.
                // Read acknowledgements independently while the sender fills a
                // small window. The barrier waits for both directions to drain.
                let mut read = peer.stream.try_clone().map_err(describe)?;
                let next = thread::scope(|scope| -> Result<u64, String> {
                    let (ack, responses) = mpsc::sync_channel::<(u64, Option<Digest>)>(PIPELINE);
                    let input = &mut peer.rx;
                    let status = progress.clone();
                    let check = scope.spawn(move || -> Result<(), String> {
                        for (tick, expected) in responses {
                            let reply = input
                                .read(&mut read, expected.is_some())
                                .map_err(describe)?;
                            if !reply.delta.is_empty() || reply.checksum != expected {
                                return Err(format!(
                                    "New player could not verify simulation tick {}",
                                    tick + origin
                                ));
                            }
                            if expected.is_some() {
                                status.checked.store(tick + 1, Ordering::Release);
                            }
                            status.next.store(tick + 1, Ordering::Release);
                        }
                        Ok(())
                    });
                    let mut next = first;
                    let sent = (|| -> Result<(), String> {
                        loop {
                            let Some(row) = rx
                                .recv_timeout(TIMEOUT)
                                .map_err(|_| "Live command stream ended.")?
                            else {
                                break;
                            };
                            if row.tick != next {
                                return Err("Missing commands during catch-up.".into());
                            }
                            let packet = &row.packet;
                            peer.tx
                                .send(&mut peer.stream, &packet.delta, packet.checksum)
                                .map_err(describe)?;
                            if next >= first + delay {
                                ack.send((next, packet.checksum))
                                    .map_err(|_| "New player stopped verifying the game.")?;
                            }
                            next += 1;
                            progress.consumed.fetch_add(row.size(), Ordering::Release);
                        }
                        Ok(())
                    })();
                    drop(ack);
                    if sent.is_err() {
                        peer.stream.shutdown();
                    }
                    check.join().map_err(|_| "Match verification stopped.")??;
                    sent?;
                    Ok(next)
                })?;
                peer.stream.set_read_timeout(None).map_err(describe)?;
                finished
                    .send((next, peer, assist))
                    .map_err(|_| "Match ended during catch-up.")?;
                Ok(())
            })
            .map_err(describe)
    }
}
