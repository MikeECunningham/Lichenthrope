//! Optional catch-up for a guest without the original tape. The grant is
//! scoped to the host-selected prefix. No checkpoint, arbitrary pathname,
//! campaign save or binary tape decoder is exposed to the network.
use super::{Attempt, Group, Header, Keys, LEVEL, Peer, RETURN, describe, inputs, wire};
use crate::chronicle::{
    Reader, Writer,
    resume::{Point, Resolved},
    tape,
};
use std::path::Path;

const LIMIT: u64 = 2_000_000;
const BYTES: usize = 128 * 1024 * 1024;
const CHUNK: usize = 128 * 1024;
const BAD: &str = "Invalid command history from host.";
const LOCAL: &str = "This save requires a local copy of the original recording.";

impl Group {
    pub(in crate::chronicle::link) fn resume(
        &mut self,
        point: Point,
        root: &Path,
        attempt: &Attempt,
    ) -> Result<(Resolved, Header), String> {
        if point.players != self.total || !(2..=32).contains(&self.total) || point.ticks == 0 {
            return Err("The number of seats does not match this save.".into());
        }
        let found = point.resolve(root, self.total);
        attempt.check()?;
        if self.local.base == 0 {
            let (local, header) = found?;
            for peer in &mut self.peers {
                match peer.receive_part()?.as_slice() {
                    b"ready" => continue,
                    b"history" => {
                        if point.ticks > LIMIT || point.validate_transfer(&header).is_err() {
                            peer.send_part(b"local")?;
                            return Err(LOCAL.into());
                        }
                        let mut reader = Reader::open(&local.path).map_err(describe)?;
                        if reader.id != local.source {
                            return Err("The recording changed during admission.".into());
                        }
                        peer.send_part(&serde_json::to_vec(&header).map_err(|e| e.to_string())?)?;
                        send(&mut reader, point.ticks, attempt, |bytes| {
                            peer.send_part(bytes)
                        })?;
                    }
                    _ => return Err("Unexpected guest request.".into()),
                }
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
            host.send_part(b"history")?;
            let raw = host.receive_part()?;
            if raw == b"local" {
                return Err(LOCAL.into());
            }
            let header: Header = serde_json::from_slice(&raw).map_err(|_| BAD)?;
            point.validate_transfer(&header)?;
            let staged = point.stage(root).map_err(describe)?;
            let writer = Writer::create(staged.path.clone(), &header).map_err(describe)?;
            receive(writer, point, attempt, || host.receive_part())?;
            eprintln!("Command party received and verified {} ticks", point.ticks);
            Ok((staged, header))
        }
    }
}

impl Peer {
    fn send_part(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.tx
            .send_invite(&mut self.stream, bytes)
            .map_err(describe)
    }
    fn receive_part(&mut self) -> Result<Vec<u8>, String> {
        self.rx.receive_invite(&mut self.stream).map_err(describe)
    }
}

fn send(
    reader: &mut Reader,
    ticks: u64,
    attempt: &Attempt,
    mut write: impl FnMut(&[u8]) -> Result<(), String>,
) -> Result<(), String> {
    let mut buffer = Vec::with_capacity(CHUNK);
    let mut frame = Vec::new();
    let mut remaining = BYTES;
    for tick in 0..ticks {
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
    mut read: impl FnMut() -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    let mut remaining = BYTES;
    let mut tick = 0;
    let mut held = Keys::new();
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
            tick += 1;
        }
    }
    if writer.commit().map_err(describe)? != point.digest {
        return Err("The received inputs do not match the requested save.".into());
    }
    Ok(())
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
            let err = receive(writer, point, &attempt, || Ok(frame.clone())).unwrap_err();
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
        for i in 0..=point.ticks {
            writer
                .push(&[], i.is_multiple_of(2).then_some([i as u8; 16]))
                .unwrap();
        }
        writer.commit().unwrap();
        let mut reader = Reader::open(&source.path).unwrap();
        point.digest = reader.prefix_id(point.ticks).unwrap();
        let mut reader = Reader::open(&source.path).unwrap();
        let mut chunks = std::collections::VecDeque::new();
        send(&mut reader, point.ticks, &attempt, |c| {
            chunks.push_back(c.to_vec());
            Ok(())
        })
        .unwrap();
        assert!(chunks.len() >= 3);
        let dest = point.stage(&root).unwrap();
        receive(
            Writer::create(dest.path.clone(), &header).unwrap(),
            point,
            &attempt,
            || Ok(chunks.pop_front().unwrap()),
        )
        .unwrap();
        assert!(chunks.is_empty());
        assert_eq!(Reader::open(&dest.path).unwrap().count, point.ticks);
    }
}
