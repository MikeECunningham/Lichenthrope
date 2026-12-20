// SPDX-License-Identifier: Apache-2.0
//! Status piggybacks on the normal version challenge without adding a
//! separate packet type. Only published host metadata enters this cache.
use super::*;
use std::sync::Mutex;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Status {
    pub(crate) players: u32,
    pub(crate) open: u32,
    pub(crate) automatic: bool,
    pub(crate) late: bool,
    pub(crate) waiting: bool,
}
fn encode(status: Status, kind: i32) -> Option<Vec<u8>> {
    let mut obj = Writer::object();
    obj.set(c"directory", 1u32);
    obj.set(c"players", status.players);
    obj.set(c"open", status.open);
    obj.set(c"automatic", status.automatic);
    obj.set(c"late", status.late);
    obj.set(c"waiting", status.waiting);
    let packet = obj.packet(kind.try_into().ok()?);
    compression::pack(packet.bytes(), 1)
}

pub(crate) fn decode(data: &[u8], kind: i32) -> Option<Status> {
    if data.len() > 2048 {
        return None;
    }
    let mut scratch = [0; 1024];
    let n = compression::decode(data, &mut scratch)?;
    let (tag, r) = document::packet(scratch.get(..n)?, 128)?;
    if i32::from(tag) != kind {
        return None;
    }
    if r.get::<u32>(c"directory")? != 1 {
        return None;
    }
    Some(Status {
        players: r.get(c"players")?,
        open: r.get(c"open")?,
        automatic: r.get(c"automatic")?,
        late: r.get(c"late")?,
        waiting: r.get(c"waiting")?,
    })
}

struct Greeting {
    kind: i32,
    status: Status,
    bytes: Vec<u8>,
}
static CURRENT: Mutex<Option<Greeting>> = Mutex::new(None);

pub(crate) fn publish(kind: i32, status: Status) {
    let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    if current
        .as_ref()
        .is_some_and(|g| g.status == status && g.kind == kind)
    {
        return;
    }
    if let Some(bytes) = encode(status, kind) {
        *current = Some(Greeting {
            kind,
            status,
            bytes,
        });
    }
}
pub(crate) fn with_bytes<T>(send: impl FnOnce(&[u8]) -> T) -> T {
    let current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    send(current.as_ref().map_or(&[], |g| g.bytes.as_slice()))
}

pub(crate) fn greeting_round_trip_and_bounds() {
    let status = Status {
        players: 19,
        open: 5,
        automatic: true,
        late: false,
        waiting: true,
    };
    let data = encode(status, 12).unwrap();
    assert_eq!(decode(&data, 12), Some(status));
    assert_eq!(decode(&data, 11), None);
    assert_eq!(decode(&data[..data.len() - 1], 12), None);
    assert_eq!(decode(&[0; 2049], 12), None);
}
