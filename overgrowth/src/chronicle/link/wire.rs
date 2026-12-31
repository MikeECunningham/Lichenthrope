//! A stream carries one delimited, ordered input delta per tick. Bind each
//! tag to both random challenges, direction and implicit sequence number.
//! There is no remote file selection, object deserialization or scripting.
use super::{Action, Change, Digest, State};
use std::io::{self, Read, Write};

const MAX_INVITE: usize = 256 * 1024;
pub(super) const MAX_FRAME: usize = 60 * 1024;
// A full relay can carry 31 peers' changes. Bound the packet in bytes
// instead of imposing an additional room-wide limit of 16 keys per seat.
const MIN_ACTION_BYTES: usize = 2 + 1 + 3 * 4;
const MAX_KEYS: usize = MAX_FRAME / MIN_ACTION_BYTES;
pub(super) const NONCE: usize = 32;
pub(super) const HELLO: usize = 98;
pub(super) struct Codec {
    key: [u8; 32],
    direction: u8,
    index: u64,
    scratch: Vec<u8>,
    pub bytes: u64,
}

fn bad(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

#[derive(Clone)]
pub(super) struct Packet {
    pub delta: Vec<Change>,
    pub checksum: Option<Digest>,
}

impl Packet {
    /// Before the first live row a newcomer reports its position in the
    /// confirmed prefix. The marker is scoped to this handshake phase.
    pub(super) fn loading(tick: u64) -> Digest {
        let mut data = *b"LCT-LOAD........";
        data[8..].copy_from_slice(&tick.to_le_bytes());
        data
    }
    pub(super) fn loaded(&self, previous: u64, end: u64) -> Result<u64, String> {
        const BAD: &str = "Invalid timeline loading progress.";
        let data = self.checksum.ok_or(BAD)?;
        let tick = u64::from_le_bytes(data[8..].try_into().unwrap());
        if !self.delta.is_empty()
            || tick <= previous
            || tick > end
            || data != Self::loading(tick)
            || tick != end && !tick.is_multiple_of(super::LOAD_INTERVAL)
        {
            return Err(BAD.into());
        }
        Ok(tick)
    }
    pub(super) fn level(id: [u8; 32], checked: bool) -> Self {
        let mut name = super::LEVEL.to_owned();
        name.extend(id);
        Self {
            delta: vec![Change(Action(0, name), State::default())],
            checksum: checked.then_some([0; 16]),
        }
    }
    pub(super) fn boundary(&self) -> Result<Option<[u8; 32]>, String> {
        let Some(Change(action, state)) =
            self.delta.iter().find(|c| c.0.1.starts_with(super::LEVEL))
        else {
            return Ok(None);
        };
        if self.delta.len() != 1
            || action.0 != 0
            || *state != State::default()
            || self.checksum.is_some_and(|value| value != [0; 16])
        {
            return Err("Mixed command and scene boundary".into());
        }
        let hash = action.1[super::LEVEL.len()..]
            .try_into()
            .map_err(|_| "Invalid scene boundary")?;
        Ok(Some(hash))
    }
}

pub(super) fn encode(
    delta: &[Change],
    checksum: Option<Digest>,
    out: &mut Vec<u8>,
) -> io::Result<()> {
    out.clear();
    append(delta, checksum, out)
}

fn append(delta: &[Change], checksum: Option<Digest>, out: &mut Vec<u8>) -> io::Result<()> {
    let start = out.len();
    if delta.len() > MAX_KEYS {
        return Err(bad("too many changed bindings"));
    }
    if let Some(checksum) = checksum {
        out.extend(checksum)
    }
    for Change(Action(seat, name), state) in delta {
        if !valid(*seat, name, *state) {
            return Err(bad("invalid input for command link"));
        }
        out.push(*seat as u8);
        out.push(name.len() as u8);
        out.extend(name);
        out.extend(state.count.to_le_bytes());
        out.extend(state.deep.to_le_bytes());
        out.extend(state.bits.to_le_bytes());
    }
    if out.len() - start > MAX_FRAME {
        return Err(bad("oversized command frame"));
    }
    Ok(())
}
fn valid(seat: u32, name: &[u8], s: State) -> bool {
    if name == super::pause::REQUEST {
        return seat < 32 && s == State::default();
    }
    if super::pause::Pulse::parse(name).is_some()
        || name == super::RETURN
        || (name.starts_with(super::LEVEL) && name.len() == super::LEVEL.len() + 32)
    {
        return seat == 0 && s == State::default();
    }
    if super::super::orders::reserved(name) {
        return super::super::orders::valid(seat, name, s);
    }
    seat < 64
        && (1..=96).contains(&name.len())
        && name
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || b"._- ".contains(c))
        && f32::from_bits(s.bits).abs() <= 8192.0
        && (0..i32::MAX).contains(&s.count)
        && (0..i32::MAX).contains(&s.deep)
}
fn take<const N: usize>(src: &mut &[u8]) -> io::Result<[u8; N]> {
    src.split_off(..N)
        .and_then(|part| part.try_into().ok())
        .ok_or_else(|| bad("short command"))
}
pub(super) fn decode(mut src: &[u8], heartbeat: bool) -> io::Result<Packet> {
    if src.len() > MAX_FRAME {
        return Err(bad("oversized command frame"));
    }
    let checksum = if heartbeat {
        Some(take(&mut src)?)
    } else {
        None
    };
    let mut delta = vec![];
    while !src.is_empty() {
        if delta.len() >= MAX_KEYS {
            return Err(bad("too many actions"));
        }
        let [seat, n] = take(&mut src)?;
        let name = src
            .split_off(..n as usize)
            .ok_or_else(|| bad("invalid binding length"))?;
        let s = State {
            count: i32::from_le_bytes(take(&mut src)?),
            deep: i32::from_le_bytes(take(&mut src)?),
            bits: u32::from_le_bytes(take(&mut src)?),
        };
        if !valid(u32::from(seat), name, s) {
            return Err(bad("invalid command"));
        }
        delta.push(Change(Action(seat.into(), name.to_vec()), s));
    }
    Ok(Packet { delta, checksum })
}

impl Codec {
    // Count only complete, successfully transferred frames. These counters are
    // separate from the protocol index, the session report and replay hashes.
    fn uploaded(&mut self, size: usize) {
        self.bytes += size as u64;
        lichenthrope_game::traffic::sent(size);
    }

    fn downloaded(&mut self, size: usize) {
        self.bytes += size as u64;
        lichenthrope_game::traffic::received(size);
    }

    pub fn new(key: [u8; 32], host: bool) -> Self {
        Self {
            key,
            direction: u8::from(host),
            index: 0,
            scratch: Vec::new(),
            bytes: 0,
        }
    }
    fn tag(&self, body: &[u8]) -> blake3::Hash {
        let mut h = blake3::Hasher::new_keyed(&self.key);
        h.update(&[self.direction])
            .update(&self.index.to_le_bytes())
            .update(body);
        h.finalize()
    }
    pub fn send_setup<const N: usize>(
        &mut self,
        out: &mut impl Write,
        options: &[u8; N],
    ) -> io::Result<()> {
        self.scratch.clear();
        self.scratch.extend_from_slice(options);
        let tag = self.tag(&self.scratch);
        out.write_all(options)?;
        out.write_all(tag.as_bytes())?;
        self.index += 1;
        self.uploaded(N + 32);
        Ok(())
    }
    pub fn receive_setup<const N: usize>(&mut self, input: &mut impl Read) -> io::Result<[u8; N]> {
        let mut bytes = [0; N];
        let mut tag = [0; 32];
        input.read_exact(&mut bytes)?;
        input.read_exact(&mut tag)?;
        self.scratch.clear();
        self.scratch.extend_from_slice(&bytes);
        if self.tag(&self.scratch) != tag {
            return Err(bad("invalid session fingerprint"));
        }
        self.index += 1;
        self.downloaded(N + 32);
        Ok(bytes)
    }
    // Negotiate a bounded, authenticated lobby manifest before any command
    // packets. Authenticate its length before allocating or parsing JSON.
    pub fn send_invite(&mut self, out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
        let mut header = [0; 52];
        if !(1..=MAX_INVITE).contains(&bytes.len()) {
            return Err(bad("invalid match description size"));
        }
        header[..4].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        header[4..36].copy_from_slice(blake3::hash(bytes).as_bytes());
        self.send_setup(out, &header)?;
        out.write_all(bytes)?;
        self.uploaded(bytes.len());
        Ok(())
    }
    pub fn receive_invite(&mut self, input: &mut impl Read) -> io::Result<Vec<u8>> {
        let header = self.receive_setup::<52>(input)?;
        let size = u32::from_le_bytes(header[..4].try_into().unwrap()) as usize;
        if !(1..=MAX_INVITE).contains(&size) || header[36..].iter().any(|&byte| byte != 0) {
            return Err(bad("invalid match description size"));
        }
        let mut bytes = vec![0; size];
        input.read_exact(&mut bytes)?;
        if blake3::hash(&bytes).as_bytes()[..] != header[4..36] {
            return Err(bad("invalid match description"));
        }
        self.downloaded(size);
        Ok(bytes)
    }

    pub fn send(
        &mut self,
        stream: &mut impl Write,
        delta: &[Change],
        checksum: Option<Digest>,
    ) -> io::Result<()> {
        // Reuse the frame allocation on every tick. The prefix and tag
        // are not part of the authenticated body in this protocol.
        self.scratch.clear();
        self.scratch.extend([0, 0]);
        append(delta, checksum, &mut self.scratch)?;
        let size = self.scratch.len() - 2;
        let tag = self.tag(&self.scratch[2..]);
        self.scratch[..2].copy_from_slice(&(size as u16).to_le_bytes());
        self.scratch.extend(&tag.as_bytes()[..16]);
        stream.write_all(&self.scratch)?;
        self.index += 1;
        self.uploaded(self.scratch.len());
        Ok(())
    }
    pub fn read(&mut self, stream: &mut impl Read, heartbeat: bool) -> io::Result<Packet> {
        let mut size = [0; 2];
        stream.read_exact(&mut size)?;
        let n = u16::from_le_bytes(size) as usize;
        if n > MAX_FRAME {
            return Err(bad("oversized frame"));
        }
        self.scratch.resize(n, 0);
        stream.read_exact(&mut self.scratch)?;
        let mut actual = [0; 16];
        stream.read_exact(&mut actual)?;
        let expected = self.tag(&self.scratch);
        let diff = actual
            .iter()
            .zip(expected.as_bytes())
            .fold(0u8, |v, (a, b)| v | (a ^ b));
        if diff != 0 {
            return Err(bad("command authentication failed"));
        }
        let packet = decode(&self.scratch, heartbeat)?;
        self.index += 1;
        self.downloaded(size.len() + n + actual.len());
        Ok(packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loading_is_strictly_forward_and_never_contains_inputs() {
        let mut note = Packet {
            delta: vec![],
            checksum: Some(Packet::loading(600)),
        };
        assert_eq!(note.loaded(0, 701).unwrap(), 600);
        assert!(note.loaded(600, 701).is_err());
        assert!(note.loaded(0, 599).is_err());
        note.checksum = Some(Packet::loading(701));
        assert!(note.loaded(0, 704).is_err());
        assert_eq!(note.loaded(600, 701).unwrap(), 701);
        note.delta
            .push(Change(Action(0, b"up".to_vec()), State::default()));
        assert!(note.loaded(600, 701).is_err());
    }

    #[test]
    fn setup_checks_the_manifest_before_use() {
        let mut tx = Codec::new([13; 32], true);
        let mut frame = vec![];
        tx.send_invite(&mut frame, b"test").unwrap();
        assert_eq!(
            Codec::new([13; 32], true)
                .receive_invite(&mut frame.as_slice())
                .unwrap(),
            b"test"
        );
        for offset in [0, 6, 51, 52, 84, 87] {
            let mut bad = frame.clone();
            bad[offset] ^= 1;
            assert!(
                Codec::new([13; 32], true)
                    .receive_invite(&mut bad.as_slice())
                    .is_err()
            );
        }
        assert!(
            tx.send_invite(&mut frame, &vec![0; MAX_INVITE + 1])
                .is_err()
        );
    }

    #[test]
    fn packets_bind_direction_sequence_and_every_bit() {
        let changes = [Change(
            Action(0, b"jump".to_vec()),
            State {
                count: 3,
                deep: 0,
                bits: 0.125f32.to_bits(),
            },
        )];
        let mut wire = vec![];
        Codec::new([5; 32], true)
            .send(&mut wire, &changes, Some([2; 16]))
            .unwrap();
        let mut rx = Codec::new([5; 32], true);
        let p = rx.read(&mut &wire[..], true).unwrap();
        assert_eq!(p.delta, changes);
        assert_eq!(p.checksum, Some([2; 16]));
        assert!(rx.read(&mut &wire[..], true).is_err());
        assert!(
            Codec::new([5; 32], false)
                .read(&mut &wire[..], true)
                .is_err()
        );
        for i in 0..wire.len() {
            wire[i] ^= 1;
            assert!(
                Codec::new([5; 32], true)
                    .read(&mut &wire[..], true)
                    .is_err()
            );
            wire[i] ^= 1;
        }
    }
    #[test]
    fn packets_are_bounded_and_reject_nonfinite_inputs() {
        let mut bad = vec![0, 1, b'x'];
        bad.extend([0; 8]);
        bad.extend(f32::NAN.to_le_bytes());
        for n in 1..=bad.len() {
            assert!(decode(&bad[..n], false).is_err())
        }
        assert!(decode(&[0; 4], true).is_err());
        assert!(decode(&[], false).unwrap().delta.is_empty());
    }
}
