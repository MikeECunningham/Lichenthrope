//! Optional catch-up for a guest without the original tape. The grant is
//! scoped to the host-selected prefix. No checkpoint, arbitrary pathname,
//! campaign save or binary tape decoder is exposed to the network.
use super::{Attempt, Group, Header, Keys, LEVEL, Peer, RETURN, describe, inputs, wire};
use crate::chronicle::{
    Reader, Writer,
    resume::{Point, Resolved, Transfer},
    tape,
};
use std::path::Path;

const LIMIT: u64 = 2_000_000;
const BYTES: usize = 128 * 1024 * 1024;
const CHUNK: usize = 128 * 1024;
const BAD: &str = "Invalid command history from host.";
const LOCAL: &str = "This game requires a matching local timeline.";

impl Group {
    pub(in crate::chronicle::link) fn resume(
        &mut self,
        point: Point,
        scope: Transfer,
        root: &Path,
        attempt: &Attempt,
    ) -> Result<(Resolved, Header), String> {
        if point.players != self.total || !(1..=32).contains(&self.total) || point.ticks == 0 {
            return Err("The number of seats does not match this save.".into());
        }
        let mut prefixes = Default::default();
        let found = point.resolve(root, self.total, &mut prefixes);
        attempt.check()?;
        if self.local.base == 0 {
            let (local, header) = found?;
            for peer in &mut self.peers {
                let request = peer.receive_part()?;
                if request == b"ready" {
                    continue;
                }
                let mut reader = Reader::open(&local.path).map_err(describe)?;
                if reader.id != local.source {
                    return Err("The replay changed during admission.".into());
                }
                serve(
                    peer,
                    &request,
                    &mut reader,
                    point,
                    Transfer::Initial,
                    attempt,
                )?;
            }
            Ok((local, header))
        } else {
            let host = &mut self.peers[0];
            if let Ok(local) = found {
                host.send_part(b"ready")?;
                return Ok(local);
            }
            if point.ticks > LIMIT {
                return Err(LOCAL.into());
            }
            // A guest may have a previous save from this same match. Offer
            // one digest and a tick only. The host may send just the tail.
            let mut earlier = prefixes.earlier();
            if let Some(local) = &earlier {
                let mut request = b"after".to_vec();
                request.extend_from_slice(&local.count.to_le_bytes());
                request.extend_from_slice(&local.id);
                host.send_part(&request)?;
            } else {
                host.send_part(b"history")?;
            }
            let raw = host.receive_part()?;
            if raw == b"local" {
                return Err(LOCAL.into());
            }
            let header: Header = if raw == b"tail" {
                earlier.as_ref().ok_or(BAD)?.header.clone()
            } else {
                earlier = None;
                serde_json::from_slice(&raw).map_err(|_| BAD)?
            };
            point.validate_transfer(&header, scope)?;
            let mut staged = point.stage(root).map_err(describe)?;
            let writer = Writer::create(staged.path.clone(), &header).map_err(describe)?;
            let reused = earlier.as_ref().map_or(0, |r| r.count);
            staged.anchors = receive(writer, point, attempt, prefixes, earlier, || {
                host.receive_part()
            })?;
            lichenthrope_game::timeline::log(
                false,
                &format!(
                    "Command party received and verified {} ticks ({} local, {} received)",
                    point.ticks,
                    reused,
                    point.ticks - reused
                ),
            );
            Ok((staged, header))
        }
    }
}

impl Peer {
    pub(super) fn send_part(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.tx
            .send_invite(&mut self.stream, bytes)
            .map_err(describe)
    }
    pub(super) fn receive_part(&mut self) -> Result<Vec<u8>, String> {
        self.rx.receive_invite(&mut self.stream).map_err(describe)
    }
}

// Keep the same restrictions on both full and incremental transfers.
// A matching prefix alone never grants access to another save or file.
fn from_request(reader: &mut Reader, request: &[u8], ticks: u64) -> Result<u64, String> {
    if request == b"history" {
        return Ok(0);
    }
    let bytes = request.strip_prefix(b"after").ok_or(BAD)?;
    let (tick, id) = bytes.split_first_chunk::<8>().ok_or(BAD)?;
    let at = u64::from_le_bytes(*tick);
    if at == 0 || at >= ticks || id.len() != 32 {
        return Err(BAD.into());
    }
    let (digest, offset) = reader.prefix_location(at).map_err(describe)?;
    if id != digest {
        return Ok(0);
    }
    reader.jump(offset).map_err(describe)?;
    Ok(at)
}
pub(super) fn serve(
    peer: &mut Peer,
    request: &[u8],
    reader: &mut Reader,
    point: Point,
    scope: Transfer,
    attempt: &Attempt,
) -> Result<(), String> {
    if point.ticks > LIMIT {
        peer.send_part(b"local")?;
        return Err(LOCAL.into());
    }
    if let Err(reason) = point.validate_transfer(&reader.header, scope) {
        // The remote response is deliberately generic. Keep the diagnostic
        // on the host, which owns the recording and its mod state.
        peer.send_part(b"local")?;
        return Err(reason);
    }
    let start = from_request(reader, request, point.ticks)?;
    if start == 0 {
        peer.send_part(&serde_json::to_vec(&reader.header).map_err(|e| e.to_string())?)?;
    } else {
        peer.send_part(b"tail")?;
    }
    send(reader, start, point.ticks, attempt, |bytes| {
        peer.send_part(bytes)
    })
}

fn send(
    reader: &mut Reader,
    start: u64,
    ticks: u64,
    attempt: &Attempt,
    mut write: impl FnMut(&[u8]) -> Result<(), String>,
) -> Result<(), String> {
    let mut buffer = Vec::with_capacity(CHUNK);
    let mut frame = Vec::new();
    let mut remaining = BYTES;
    for tick in start..ticks {
        attempt.check()?;
        let (delta, hash) = reader.next(tick).map_err(describe)?;
        wire::encode(&delta, hash, &mut frame).map_err(describe)?;
        remaining = remaining.checked_sub(frame.len() + 4).ok_or(LOCAL)?;
        if buffer.len() + frame.len() + 4 > CHUNK {
            write(&buffer)?;
            buffer.clear();
        }
        buffer.extend_from_slice(&tape::row_length(frame.len(), hash.is_some()));
        buffer.extend_from_slice(&frame);
    }
    write(&buffer)
}

fn receive(
    mut writer: Writer,
    point: Point,
    attempt: &Attempt,
    mut prefixes: crate::chronicle::resume::Prefixes,
    mut earlier: Option<Reader>,
    mut read: impl FnMut() -> Result<Vec<u8>, String>,
) -> Result<Vec<[u8; 32]>, String> {
    let mut matched = vec![];
    let mut remaining = BYTES;
    let mut tick = 0;
    let mut held = Keys::new();
    let mut append = |packet: super::Packet| -> Result<(), String> {
        if packet
            .delta
            .iter()
            .any(|c| c.0.0 >= point.players || c.0.1 == RETURN || c.0.1.starts_with(LEVEL))
        {
            return Err(BAD.into());
        }
        inputs::patch(&mut held, packet.delta.clone())?;
        writer
            .push(&packet.delta, packet.checksum)
            .map_err(describe)?;
        if let Some(id) = prefixes.matched(&writer) {
            matched.push(id);
        }
        Ok(())
    };
    if let Some(source) = &mut earlier {
        while tick < source.count {
            attempt.check()?;
            let (delta, checksum) = source.next(tick).map_err(describe)?;
            append(super::Packet { delta, checksum })?;
            tick += 1;
        }
    }
    while tick < point.ticks {
        attempt.check()?;
        let bytes = read()?;
        if bytes.is_empty() || bytes.len() > CHUNK {
            return Err(BAD.into());
        }
        remaining = remaining.checked_sub(bytes.len()).ok_or(BAD)?;
        let mut src = bytes.as_slice();
        while !src.is_empty() {
            let (n, checked) =
                tape::read_length(src.split_off(..4).ok_or(BAD)?.try_into().unwrap());
            if n > wire::MAX_FRAME || tick == point.ticks {
                return Err(BAD.into());
            }
            let packet = wire::decode(src.split_off(..n).ok_or(BAD)?, checked).map_err(describe)?;
            append(packet)?;
            tick += 1;
        }
    }
    if writer.commit().map_err(describe)? != point.digest {
        return Err("The received inputs do not match the requested save.".into());
    }
    Ok(matched)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chronicle::{Action, Change, State};
    fn test_header() -> Header {
        Header {
            level: "Data/Levels/Test.xml".into(),
            seed: 42,
            no_dialogues: false,
            entry: None,
            environment: Some(crate::chronicle::environment::tests::sample()),
            level_history: Default::default(),
            witness: crate::chronicle::tape::WITNESS,
        }
    }

    #[test]
    fn a_live_prefix_keeps_its_roster_and_can_be_completed_with_just_the_new_rows() {
        use crate::chronicle::{arrivals, entry::Entry, match_setup};
        let root = std::env::temp_dir();
        let attempt = Attempt::default();
        let mut header = test_header();
        let opts = match_setup::Options {
            mode: Some("deathmatch".into()),
            players: Some(1),
            ..Default::default()
        };
        header.entry = Some(Entry::lobby(&opts, None));
        let mut point = Point {
            players: 2,
            ticks: 4,
            header: [0; 32],
            digest: [0; 32],
        };
        let source = point.stage(&root).unwrap();
        let mut writer = Writer::create(source.path.clone(), &header).unwrap();
        writer.push(&[], Some([1; 16])).unwrap();
        let mut before = writer.live().unwrap();
        writer
            .push(
                &[arrivals::command(&lichenthrope_game::timeline::Arrival {
                    id: 44,
                    index: 1,
                    team: 2,
                    policy: 0,
                    ledge_assist: false,
                    name: "Bird".into(),
                })],
                None,
            )
            .unwrap();
        let after = writer.live().unwrap();
        let at_join = after.id;
        writer
            .push(&[Change(Action(1, b"up".to_vec()), State::default())], None)
            .unwrap();
        writer.push(&[], Some([4; 16])).unwrap();
        let mut live = writer.live().unwrap();
        point.digest = live.id;
        // The host can continue writing without changing any earlier offer.
        writer.push(&[], Some([5; 16])).unwrap();
        assert_eq!((before.count, before.joined), (1, 0));
        assert_eq!((after.count, after.joined), (2, 2));
        assert_eq!(Point::for_reader(&before).unwrap().players, 1);
        assert_eq!(Point::for_reader(&after).unwrap().players, 2);
        assert!(before.next(0).is_ok());
        assert!(before.next(1).is_err());
        let start = live.offset().unwrap();
        assert_eq!(live.prefix_id(1).unwrap(), before.id);
        assert_eq!(live.prefix_id(2).unwrap(), at_join);
        let mut request = b"after".to_vec();
        request.extend_from_slice(&2u64.to_le_bytes());
        assert!(from_request(&mut live, &request, 4).is_err());
        request.extend_from_slice(&before.id);
        assert_eq!(from_request(&mut live, &request, 4).unwrap(), 0);
        assert_eq!(live.offset().unwrap(), start);
        request[13..].copy_from_slice(&at_join);
        assert_eq!(from_request(&mut live, &request, 4).unwrap(), 2);
        let pos = live.offset().unwrap();
        assert!(pos > start);
        assert_eq!(live.prefix_id(1).unwrap(), before.id);
        assert_eq!(live.offset().unwrap(), pos);
        let mut parts = std::collections::VecDeque::new();
        send(&mut live, 2, 4, &attempt, |part| {
            parts.push_back(part.to_vec());
            Ok(())
        })
        .unwrap();
        let dest = point.stage(&root).unwrap();
        receive(
            Writer::create(dest.path.clone(), &header).unwrap(),
            point,
            &attempt,
            Default::default(),
            Some(after),
            || Ok(parts.pop_front().unwrap()),
        )
        .unwrap();
        assert!(parts.is_empty());
        let restored = Reader::open(&dest.path).unwrap();
        assert_eq!(
            (restored.count, restored.id, restored.joined),
            (4, point.digest, 2)
        );
        writer.commit().unwrap();
        let mut full = Reader::open(&source.path).unwrap();
        assert_eq!(full.count, 5);
        assert_eq!(full.prefix_id(4).unwrap(), point.digest);
    }

    #[test]
    fn authenticated_history_is_checked_for_truncation_extra_frames_seat_and_control_inputs() {
        let point = Point {
            players: 2,
            ticks: 1,
            header: [0; 32],
            digest: [0; 32],
        };
        let root = std::env::temp_dir();
        let attempt = Attempt::default();
        let check = |frame: Vec<u8>| {
            let staging = point.stage(&root).unwrap();
            let path = staging.path.clone();
            let writer = Writer::create(path.clone(), &test_header()).unwrap();
            let err = receive(writer, point, &attempt, Default::default(), None, || {
                Ok(frame.clone())
            })
            .unwrap_err();
            drop(staging);
            assert!(!path.parent().unwrap().exists());
            err
        };
        let mut row = Vec::new();
        let next = [LEVEL, &[0; 32]].concat();
        for (seat, name) in [(2, b"jump".as_slice()), (0, RETURN), (0, next.as_slice())] {
            wire::encode(
                &[Change(Action(seat, name.to_vec()), State::default())],
                Some([0; 16]),
                &mut row,
            )
            .unwrap();
            assert_eq!(
                check([&(row.len() as u32).to_le_bytes()[..], &row].concat()),
                BAD
            );
        }
        let block = [&16u32.to_le_bytes()[..], &[0u8; 16]].concat();
        for frame in [
            vec![],
            block[..2].to_vec(),
            block[..19].to_vec(),
            block.repeat(2),
        ] {
            assert_eq!(check(frame), BAD)
        }
        assert!(check(block).contains("do not match"));
    }

    #[test]
    fn staged_transfers_never_reuse_a_recently_released_directory() {
        let point = Point {
            players: 2,
            ticks: 1,
            header: [0; 32],
            digest: [0; 32],
        };
        let root = std::env::temp_dir();
        let first = point.stage(&root).unwrap();
        let old = first.path.clone();
        let active = point.stage(&root).unwrap();
        std::fs::write(&active.path, b"receiving").unwrap();
        drop(first);
        let later = point.stage(&root).unwrap();
        assert_ne!(old, later.path);
        assert!(!old.parent().unwrap().exists());
        drop(later);
        assert_eq!(std::fs::read(&active.path).unwrap(), b"receiving");
    }

    #[test]
    fn recovery_reproduces_a_multi_chunk_prefix_and_ignores_future_inputs() {
        let header = test_header();
        let mut point = Point {
            players: 2,
            ticks: 24_000,
            header: [0; 32],
            digest: [0; 32],
        };
        let attempt = Attempt::default();
        let root = std::env::temp_dir();
        let source = point.stage(&root).unwrap();
        let mut writer = Writer::create(source.path.clone(), &header).unwrap();
        let mut prefixes = crate::chronicle::resume::Prefixes::default();
        let mut expected = Vec::new();
        for i in 0..=point.ticks {
            // A local save may refer to this run or to a different branch
            // with exactly the same seed, participants and start settings.
            if i == 1000 || i == 14_000 {
                let matching = writer.prefix_digest();
                expected.push(matching);
                prefixes.ids.insert(i, vec![[12; 32], matching]);
            }
            if i == 7000 {
                prefixes.ids.insert(i, vec![[13; 32]]);
            }
            writer
                .push(&[], i.is_multiple_of(2).then_some([i as u8; 16]))
                .unwrap();
        }
        writer.commit().unwrap();
        let mut reader = Reader::open(&source.path).unwrap();
        point.digest = reader.prefix_id(point.ticks).unwrap();

        // A returning party can have an unplayed copy of the complete
        // timeline plus cached checkpoints from a shorter save. The copy
        // made for resuming play must find the same aliases as a transfer.
        let copy = point.stage(&root).unwrap();
        let mut fork = Writer::create(copy.path.clone(), &header).unwrap();
        let mut local = crate::chronicle::resume::Prefixes {
            ids: prefixes.ids.clone(),
            ..Default::default()
        };
        let mut found = Vec::new();
        fork.prefix(&mut reader, point.ticks, |w| {
            if let Some(id) = local.matched(w) {
                found.push(id);
            }
        })
        .unwrap();
        assert_eq!(found, expected);
        assert_eq!(fork.commit().unwrap(), point.digest);

        let mut reader = Reader::open(&source.path).unwrap();
        let mut chunks = std::collections::VecDeque::new();
        send(&mut reader, 0, point.ticks, &attempt, |c| {
            chunks.push_back(c.to_vec());
            Ok(())
        })
        .unwrap();
        assert!(chunks.len() >= 3);
        let dest = point.stage(&root).unwrap();
        let matched = receive(
            Writer::create(dest.path.clone(), &header).unwrap(),
            point,
            &attempt,
            prefixes,
            None,
            || Ok(chunks.pop_front().unwrap()),
        )
        .unwrap();
        assert_eq!(matched, expected);
        assert!(chunks.is_empty());
        assert_eq!(Reader::open(&dest.path).unwrap().count, point.ticks);
    }
}
