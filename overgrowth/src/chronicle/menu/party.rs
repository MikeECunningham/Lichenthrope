//! Play/Join already has authenticated QUIC peers. Reuse those connections,
//! the existing match handshake, and the same command simulation used when
//! loading a timeline. The lobby stays alive for the post-match replay.
use super::{Attempt, Invite, Link, Pending, Work, worker};
use crate::chronicle::{
    library,
    resume::{Offer, Point, Transfer},
};
use lichenthrope_game::{
    screening::{self, Audience},
    timeline,
};
use std::{
    cell::RefCell,
    sync::Arc,
    time::{Duration, Instant},
};

struct Admission {
    room: Audience,
    opened: Option<[u8; 32]>,
    started: Instant,
    pending: Pending,
}

fn controllers(room: &Audience, peer: u8) -> Result<Vec<u32>, String> {
    let mut humans: Vec<_> = room
        .seats
        .iter()
        .filter(|s| s.peer == peer && !s.bot)
        .collect();
    humans.sort_by_key(|s| s.local);
    if !(1..=16).contains(&humans.len()) || humans.windows(2).any(|w| w[0].local == w[1].local) {
        return Err("Wait for all controllers to have player slots.".into());
    }
    Ok(humans.into_iter().map(|s| s.id).collect())
}

// A second connection may enter the waiting room while this guest is
// checking content or downloading history. Only its own seats and the
// connection to the host were negotiated here. The host still binds the
// complete starting roster to the initial invite.
fn same_participants(before: &Audience, now: &Audience) -> bool {
    if before.is_host || now.is_host {
        return before == now;
    }
    let mine = |seat: &&screening::Seat| seat.peer == before.local_peer && !seat.bot;
    before.generation == now.generation
        && before.host == now.host
        && before.local_leader == now.local_leader
        && before.local_peer == now.local_peer
        && before.peers == now.peers
        && before
            .seats
            .iter()
            .filter(mine)
            .eq(now.seats.iter().filter(mine))
}

impl Admission {
    fn start(
        room: Audience,
        request: Option<timeline::Match>,
        opening: Option<Point>,
    ) -> Result<Option<Self>, String> {
        let host = room.is_host;
        if let Some(point) = opening
            && (request.is_some()
                || !host
                || !room.peers.is_empty()
                || controllers(&room, room.local_peer)?.len() != point.players as usize)
        {
            return Err("The local party changed while opening this game.".into());
        }
        if host != (request.is_some() || opening.is_some()) || !host && room.peers.len() != 1 {
            return Ok(None);
        }
        let mut ids = controllers(&room, room.local_peer)?;
        let local = ids.len() as u8;
        let mut streams = Vec::with_capacity(room.peers.len());
        for &peer in &room.peers {
            // SAFETY: called by the exclusive driver at the lobby barrier.
            let Some(socket) = (unsafe { screening::commands(&room, peer) })? else {
                if host {
                    return Err("A match connection is still closing. Try starting again.".into());
                }
                return Ok(None);
            };
            let expected = if host {
                let players = controllers(&room, peer)?;
                let count = players.len() as u8;
                ids.extend(players);
                count
            } else {
                0
            };
            streams.push((expected, socket));
        }
        if ids.len() > 32 {
            return Err("A match supports up to 32 player controllers.".into());
        }
        let root = library::root();
        let draft = match request {
            Some(game) if game.slot.is_some() => {
                let point = library::saved_party(game.slot.unwrap(), &game.level)?;
                Some(Offer::Continue(point))
            }
            Some(game) => {
                if room.seats.iter().filter(|s| !s.bot).count() != ids.len() {
                    return Err("Wait for everyone to finish joining.".into());
                }
                Some(Offer::Start(Box::new(Invite::from_lobby(game, &ids)?)))
            }
            None => opening.map(Offer::Continue),
        };
        let attempt = Arc::new(Attempt::default());
        let ticket = attempt.clone();
        let work = Work::Admission(worker(move || {
            Link::lobby(local, streams, draft, &root, &ticket)
        })?);
        Ok(Some(Self {
            room,
            opened: opening.map(|p| p.header),
            started: Instant::now(),
            pending: Pending {
                work,
                attempt,
                peers: None,
                prediction: 8,
            },
        }))
    }
}

#[derive(Default)]
struct State {
    joining: Option<Admission>,
    opening: Option<(Point, screening::Reservation)>,
    error: String,
}

thread_local! { static STATE: RefCell<State> = RefCell::default(); }

pub(super) fn status() -> String {
    STATE.with_borrow_mut(|s| {
        if let Some(job) = &s.joining {
            match job.pending.work {
                Work::Admission(_) => "Connecting players to the match…".into(),
                Work::Finished => String::new(),
                Work::Content(_) => "Checking map, mods and gameplay data…".into(),
            }
        } else {
            std::mem::take(&mut s.error)
        }
    })
}

impl State {
    fn cancel(&mut self) {
        self.opening = None;
        if let Some(job) = self.joining.take() {
            job.pending.attempt.cancel();
        }
    }

    // Seal the prefix before touching the waiting room. Normal film teardown
    // publishes it and its local checkpoints. Resume from the same tick using
    // the standard party loader, without allocating or overwriting a save slot.
    fn open_current(&mut self) -> Result<(), String> {
        let point = crate::chronicle::with(|s| {
            if s.link.is_some()
                || s.reader.is_some()
                || s.first_mismatch.is_some()
                || s.error.is_some()
            {
                return Err("Only a running local game can be opened online.".to_owned());
            }
            let writer = s
                .writer
                .as_mut()
                .ok_or("This game has no shareable timeline.")?;
            let reader = writer
                .ready()
                .and_then(|w| w.live())
                .map_err(|e| e.to_string())?;
            let point = Point::for_reader(&reader).ok_or("This game has no recorded party.")?;
            if point.ticks < 2 || point.ticks != s.frame {
                return Err("Wait for the game to finish loading before opening it.".into());
            }
            point.validate_transfer(&reader.header, Transfer::OpenLocal)?;
            Ok(point)
        })?;
        // SAFETY: the frame driver has returned from all script calls.
        let port = unsafe { timeline::leave_for_online(point.players) }?;
        self.error.clear();
        timeline::log(
            false,
            &format!("Opening local game online at tick {}", point.ticks),
        );
        self.opening = Some((point, port));
        Ok(())
    }

    fn poll(&mut self) -> Result<Option<super::Ready>, String> {
        let request = timeline::take_match().transpose()?;
        let opening = self.opening.as_ref().map(|(point, _)| *point);
        // Keep a local game private until the same party has finished
        // validating its prefix. A guest connecting during that check must
        // not change the opening roster or skip the late arrival handshake.
        // SAFETY: the main thread is between menu updates and owns the session.
        let room = unsafe {
            if opening.is_some() {
                screening::audience()
            } else {
                screening::waiting_party()
            }
        };
        let Some(mut room) = room else {
            self.cancel();
            self.error.clear();
            return Ok(None);
        };
        room.peers.sort_unstable();
        let Some(job) = &mut self.joining else {
            if (room.is_host && request.is_none() && opening.is_none())
                || room
                    .seats
                    .iter()
                    .all(|s| s.bot || s.peer != room.local_peer)
            {
                return Ok(None);
            }
            self.joining = Admission::start(room, request, opening)?;
            if self.joining.is_some() {
                self.error.clear();
            }
            return Ok(None);
        };
        if !same_participants(&job.room, &room) {
            return Err("The player list changed. Start the match again.".into());
        }
        if job.started.elapsed() > Duration::from_secs(90) {
            return Err("Another player took too long to load the match.".into());
        }
        if !job.pending.done() {
            return Ok(None);
        }
        let mut job = self.joining.take().unwrap();
        match job.pending.advance()? {
            Some(mut ready) => {
                // SAFETY: same_participants just verified our waiting room.
                if let Some((_, port)) = self.opening.take()
                    && !unsafe { port.activate(&room) }
                {
                    return Err("Could not start hosting. Your match is in Replays.".into());
                }
                ready.link.party(job.room.peers, job.opened);
                Ok(Some(ready))
            }
            None => {
                self.joining = Some(job);
                Ok(None)
            }
        }
    }
}

pub(crate) fn frame() {
    if !crate::chronicle::active() {
        return;
    }
    if timeline::take_online_request() {
        if let Err(e) = STATE.with_borrow_mut(State::open_current) {
            timeline::log(true, &format!("Could not open game online: {e}"));
            STATE.with_borrow_mut(|state| state.error = e);
        }
        return;
    }
    if crate::chronicle::streaming() {
        if screening::playing() {
            // SAFETY: the driver owns the lobby and simulation between frames.
            if let Some((room, roster)) = unsafe { screening::arrivals() } {
                let result = crate::chronicle::with(|s| {
                    if s.reader.is_none()
                        && s.first_mismatch.is_none()
                        && let (Some(link), Some(writer)) = (&mut s.link, &mut s.writer)
                        && link.local_base == 0
                    {
                        return link.admission(&room, &roster, writer);
                    }
                    Ok(())
                });
                if let Err(e) = result {
                    timeline::log(true, &format!("Mid-match join failed: {e}"));
                }
            }
        }
        return;
    }
    let result = STATE.with_borrow_mut(State::poll).and_then(|ready| {
        let Some(ready) = ready else { return Ok(()) };
        library::connect_party(ready)?;
        // SAFETY: the command library just queued the validated transition.
        if !unsafe { timeline::run_party() } {
            library::leave();
            return Err("The match could not start.".into());
        }
        Ok(())
    });
    if let Err(e) = result {
        timeline::log(true, &format!("Match start failed: {e}"));
        STATE.with_borrow_mut(|state| {
            state.cancel();
            state.error = e;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_waiting_guests_can_arrive_or_leave_without_invalidating_our_seats() {
        let seat = |peer: u8| screening::Seat {
            id: u32::from(peer),
            peer,
            local: 0,
            bot: false,
        };
        let room = Audience {
            generation: 7,
            host: 255,
            local_leader: 1,
            is_host: false,
            local_peer: 1,
            seats: vec![seat(255), seat(1)],
            peers: vec![255],
        };
        let mut with_next = room.clone();
        with_next.seats.push(seat(2));
        assert!(same_participants(&room, &with_next));
        assert!(same_participants(&with_next, &room));
        let mut changed = with_next.clone();
        changed.generation += 1;
        assert!(!same_participants(&room, &changed));
        changed = with_next.clone();
        changed.seats[1].local += 1;
        assert!(!same_participants(&room, &changed));
        assert!(!same_participants(
            &Audience {
                is_host: true,
                ..room
            },
            &Audience {
                is_host: true,
                ..with_next
            }
        ));
    }
}
