// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online.
// SPDX-License-Identifier: Apache-2.0
//! Lifetime, dispatch and reclamation of Overdone's state-sync messages.
//! The deterministic command protocol never allocates these messages.
//!
//! Each OnlineMessageRef holds one ID. The producer publishes a complete
//! object with its first reference already held. Copy/assignment/destruction
//! adjust reference counts under the same lock as collection. An object's
//! storage never moves, even as the index grows or a different ID retires.
//! No constructor, codec, game callback or destructor runs under the lock.

mod codec;
mod payload;
pub(super) use payload::Payload;
mod pool;
use self::pool::{Pool, Slot};
use super::kind::PacketKind;
use crate::{NULL, Ptr};
use std::alloc::Layout;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

// The default-constructed SDK reference uses UINT32_MAX, not 0. The old
// collector also treats zero as a sentinel. Reserve both across wraparound.
const INVALID: u32 = u32::MAX;
const UNKNOWN: u16 = u16::MAX;

#[repr(C)]
struct Codec {
    size: usize,
    align: usize,
    construct: unsafe extern "C" fn(Ptr) -> Ptr,
    destroy: unsafe extern "C" fn(Ptr),
    serialize: unsafe fn(Ptr) -> Writer,
    deserialize: unsafe fn(Ptr, Reader<'_>),
    execute: unsafe extern "C" fn(Ptr, Ptr, u8),
}

const _: () = assert!(size_of::<Codec>() == 56);

use super::wire::{Packet, Reader, Writer};

struct Message {
    kind: u16,
    refs: u32,
    slot: Slot,
}

#[derive(Default)]
struct State {
    last: u32,
    messages: BTreeMap<u32, Message>,
    pool: Option<Pool>,
}

impl State {
    fn live(&mut self, id: u32) -> Option<(u16, Ptr)> {
        let message = self.messages.get_mut(&id).filter(|m| m.refs != 0)?;
        Some((message.kind, self.pool.as_mut()?.address(&mut message.slot)))
    }
}

pub(crate) struct Store {
    kinds: &'static [Codec],
    state: Mutex<State>,
}

static SERVICE: OnceLock<Store> = OnceLock::new();

pub(crate) fn service() -> &'static Store {
    SERVICE.get_or_init(|| {
        assert_eq!(unsafe { libc::atexit(shutdown) }, 0);
        Store::new(&codec::TABLE)
    })
}

impl Store {
    fn new(kinds: &'static [Codec]) -> Self {
        Self {
            kinds,
            state: Mutex::new(State::default()),
        }
    }

    /// Initialize privately. No reader can see partially populated fields,
    /// and a constructor is free to create another message.
    unsafe fn create(&self, kind: u16, initialize: impl FnOnce(Ptr)) -> u32 {
        let Some(codec) = self.kinds.get(kind as usize) else {
            return INVALID;
        };
        let layout = Layout::from_size_align(codec.size, codec.align).expect("message layout");
        let (slot, address) = {
            let mut state = self.state.lock().unwrap();
            let pool = state.pool.get_or_insert_with(Pool::default);
            let mut slot = pool.take(layout);
            let address = pool.address(&mut slot);
            (slot, address)
        };
        initialize(address);
        let mut state = self.state.lock().unwrap();
        let id = loop {
            state.last = if state.last >= INVALID - 1 {
                1
            } else {
                state.last + 1
            };
            if !state.messages.contains_key(&state.last) {
                break state.last;
            }
        };
        state.messages.insert(
            id,
            Message {
                kind,
                refs: 1,
                slot,
            },
        );
        id
    }

    pub(crate) fn acquire(&self, id: u32) {
        if id == INVALID {
            return;
        }
        if let Some(m) = self.state.lock().unwrap().messages.get_mut(&id) {
            m.refs = m.refs.checked_add(1).expect("message reference overflow");
        }
    }

    pub(crate) fn release(&self, id: u32) {
        if id == INVALID {
            return;
        }
        if let Some(m) = self.state.lock().unwrap().messages.get_mut(&id) {
            m.refs = m.refs.checked_sub(1).expect("unbalanced message reference");
        }
    }

    /// The caller holds the source reference until the new one is installed.
    /// In particular a self-assignment never exposes a transient zero count.
    pub(crate) unsafe fn replace(&self, dst: Ptr, src: Ptr) -> Ptr {
        unsafe {
            let old = read_id(dst);
            let new = read_id(src);
            if old != new {
                self.acquire(new);
                dst.cast::<u32>().write(new);
                self.release(old);
            }
        }
        dst
    }

    /// Callers must hold their OnlineMessageRef through the last use of the
    /// pointer. No iterator or reference into the BTreeMap escapes the lock.
    fn lookup(&self, id: u32) -> Option<(u16, Ptr)> {
        self.state.lock().unwrap().live(id)
    }

    /// Replace a retained singleton in the host's locked join queue. The
    /// caller holds a live reference to incoming. Keep intervening object
    /// creations ahead of the snapshot that may refer to those objects.
    fn replace_snapshot(
        &self,
        queue: &mut [u32],
        incoming: u32,
        kind: u16,
        same: impl Fn(Ptr, Ptr) -> bool,
    ) -> bool {
        let mut state = self.state.lock().unwrap();
        let mut candidate = |id: &u32| {
            state
                .live(*id)
                .and_then(|(tag, address)| (tag == kind).then_some(address))
        };
        let Some(current) = candidate(&incoming) else {
            return false;
        };
        let Some(i) = queue
            .iter()
            .position(|id| candidate(id).is_some_and(|p| same(p, current)))
        else {
            return false;
        };
        let current = state.messages.get_mut(&incoming).unwrap();
        current.refs = current
            .refs
            .checked_add(1)
            .expect("message reference overflow");
        let previous = std::mem::replace(&mut queue[i], incoming);
        state.messages.get_mut(&previous).unwrap().refs -= 1;
        drop(state);
        queue[i..].rotate_left(1);
        true
    }

    pub(crate) fn collect(&self) -> i32 {
        let retired: Vec<_> = {
            let mut state = self.state.lock().unwrap();
            let State { messages, pool, .. } = &mut *state;
            let Some(pool) = pool.as_mut() else {
                return 0;
            };
            messages
                .extract_if(.., |_, m| m.refs == 0)
                .map(|(_, mut message)| {
                    let address = pool.address(&mut message.slot);
                    (message, address)
                })
                .collect()
        };
        let count = retired.len();
        for (msg, address) in retired {
            // SAFETY: the entry is detached and no handles remain. Its
            // original codec must release members before recycling storage.
            unsafe {
                (self.kinds[msg.kind as usize].destroy)(address);
            }
            self.state
                .lock()
                .unwrap()
                .pool
                .as_mut()
                .unwrap()
                .put(msg.slot);
        }
        count as i32
    }

    /// Only during global teardown, after joining all transport workers.
    /// Later drops of static reference objects harmlessly find no entry.
    unsafe fn shutdown(&self) {
        loop {
            let mut state = self.state.lock().unwrap();
            if state.messages.is_empty() {
                state.pool = None;
                break;
            }
            for msg in state.messages.values_mut() {
                msg.refs = 0;
            }
            drop(state);
            self.collect();
        }
    }
}

extern "C" fn shutdown() {
    if let Some(service) = SERVICE.get() {
        unsafe { service.shutdown() }
    }
}

pub(crate) fn acquire(store: &Store, id: u32) {
    store.acquire(id);
}
/// A reference can only be live in an existing store. In particular,
/// dropping an unstarted session must not install a global dispatcher.
pub(crate) fn release(id: u32) {
    if let Some(store) = SERVICE.get() {
        store.release(id);
    }
}
pub(crate) fn collect(store: &Store) -> i32 {
    store.collect()
}

#[inline]
unsafe fn read_id(handle: Ptr) -> u32 {
    unsafe { handle.cast::<u32>().read() }
}

pub(crate) unsafe fn kind(store: &Store, handle: Ptr) -> u16 {
    store
        .lookup(unsafe { read_id(handle) })
        .map_or(UNKNOWN, |m| m.0)
}

pub(crate) unsafe fn data(store: &Store, handle: Ptr) -> Ptr {
    store
        .lookup(unsafe { read_id(handle) })
        .map_or(NULL, |m| m.1)
}

/// The outgoing queue holds a counted reference through the last read.
/// Resolve the entry once, even when many peers can see the message.
pub(crate) struct Outbound<'a> {
    store: &'a Store,
    id: &'a u32,
    kind: PacketKind,
    ptr: Ptr,
}

impl Store {
    /// The caller must borrow a counted, initialized, read-only message
    /// in this store. It may not be dispatched or retired during the borrow.
    pub(crate) unsafe fn outbound<'a>(&'a self, id: &'a u32) -> Option<Outbound<'a>> {
        let (tag, ptr) = self.lookup(*id)?;
        Some(Outbound {
            store: self,
            id,
            kind: PacketKind::decode(tag)?,
            ptr,
        })
    }
}

impl Outbound<'_> {
    pub(crate) fn packet(&self) -> Packet {
        let encode = self.store.kinds[self.kind as usize].serialize;
        // SAFETY: only the matching constructor may fill this slot.
        unsafe { encode(self.ptr).packet(self.kind as i8) }
    }

    pub(crate) fn category(&self) -> i32 {
        // All messages begin with a reliable byte and an aligned i32 category.
        unsafe { self.ptr.add(4).cast::<i32>().read() }
    }

    pub(crate) fn route(&self, last: bool) -> super::delivery::Route {
        let reliable = unsafe { self.ptr.read() != 0 };
        super::delivery::route(self.kind as u16, reliable, last)
    }

    /// Keep the newest appearance and scaling record per actor. Only
    /// progression snapshots are persistent SendLevelMessage packets.
    /// Other messages retain their creation order, including repeated edits.
    pub(crate) fn replace_prior(&self, queue: &mut [u32]) -> bool {
        use super::wire::messages::{AvatarCharacter, session_messages::CampaignScale};
        let same: fn(Ptr, Ptr) -> bool = match self.kind {
            PacketKind::AvatarCharacter => |a, b| unsafe {
                (*a.cast::<AvatarCharacter>()).actor_id()
                    == (*b.cast::<AvatarCharacter>()).actor_id()
            },
            PacketKind::CampaignScale => |a, b| unsafe {
                (*a.cast::<CampaignScale>()).actor_id() == (*b.cast::<CampaignScale>()).actor_id()
            },
            PacketKind::SendLevelMessage => |_, _| true,
            _ => return false,
        };
        self.store
            .replace_snapshot(queue, *self.id, self.kind as u16, same)
    }
}

pub(crate) unsafe fn deserialize(dst: Ptr, store: &Store, tag: u16, body: Reader<'_>) {
    unsafe {
        let id = store.create(tag, |ptr| {
            let codec = &store.kinds[tag as usize];
            let object = (codec.construct)(ptr);
            assert_eq!(object, ptr);
            (codec.deserialize)(object, body);
        });
        dst.cast::<u32>().write(id);
    }
}

pub(crate) unsafe fn execute(store: &Store, handle: Ptr, from: u8) {
    unsafe {
        if let Some((tag, ptr)) = store.lookup(read_id(handle)) {
            (store.kinds[tag as usize].execute)(handle, ptr, from);
        }
    }
}

pub(crate) unsafe fn make(result: Ptr, store: &Store, kind: PacketKind, init: impl FnOnce(Ptr)) {
    unsafe {
        result.cast::<u32>().write(store.create(kind as u16, init));
    }
}

pub(crate) unsafe fn send(online: Ptr, peer: Option<u8>, kind: PacketKind, init: impl FnOnce(Ptr)) {
    let store = service();
    unsafe {
        let mut id = store.create(kind as u16, init);
        let handle = (&raw mut id).cast();
        if let Some(peer) = peer {
            crate::online::online::online_send_to(online, peer, handle);
        } else {
            crate::online::online::online_send(online, handle);
        }
        store.release(id);
    }
}

/// Exercise the real codec and the global ref-count path in the linked
/// diagnostic suite. The sentinel held here keeps the packet alive even
/// when every other queue is destroyed.
pub(crate) fn verify_references(check: impl FnOnce(u32)) {
    let store = service();
    let id = unsafe {
        store.create(PacketKind::TestMessage as u16, |slot| {
            assert_eq!(
                (codec::TABLE[PacketKind::TestMessage as usize].construct)(slot),
                slot
            );
        })
    };
    assert_ne!(id, INVALID);
    check(id);
    assert_eq!(store.state.lock().unwrap().messages[&id].refs, 1);
    store.release(id);
    store.collect();
    assert!(store.lookup(id).is_none());
}

/// Exercise the real retained queue policy in the linked client, including
/// the two payloads that share a character ID but must never replace each other.
pub(super) fn joiners_receive_the_latest_state_for_each_character() {
    use super::wire::messages::session_messages::full_campaign_scale;
    let store = Store::new(&codec::TABLE);
    let avatar = |actor: i32| unsafe {
        let mut wire = Writer::object();
        wire.set(c"c", actor);
        wire.text(c"p", b"Data/Characters/guest.xml");
        let tag = PacketKind::AvatarCharacter as u16;
        let codec = &store.kinds[tag as usize];
        store.create(tag, |ptr| {
            (codec.construct)(ptr);
            (codec.deserialize)(ptr, wire.reader());
        })
    };
    let scale = |actor| unsafe {
        store.create(PacketKind::CampaignScale as u16, |ptr| {
            full_campaign_scale(ptr, actor, 1.0, 1.0, 1.0, 1.0, 0, 1.0, 0, 0, 0)
        })
    };
    let (a, b, c, d) = (avatar(7), scale(7), avatar(9), scale(9));
    let mut queue = [a, b, c, d];
    let (next, changed) = (scale(7), avatar(9));
    for id in [next, changed] {
        let message = unsafe { store.outbound(&id).unwrap() };
        assert_eq!(message.category(), 2);
        assert!(message.replace_prior(&mut queue));
        store.release(id);
    }
    assert_eq!(queue, [a, d, next, changed]);
    assert_eq!(store.collect(), 2);
    for id in queue {
        store.release(id);
    }
    assert_eq!(store.collect(), 4);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier};

    #[repr(C)]
    struct Probe {
        value: u32,
        peer: u8,
        count: *const AtomicUsize,
        nested: Option<(usize, u32)>,
    }
    unsafe extern "C" fn construct(dst: Ptr) -> Ptr {
        unsafe {
            dst.cast::<Probe>().write(Probe {
                value: 0,
                peer: 0,
                count: std::ptr::null(),
                nested: None,
            });
        }
        dst
    }
    unsafe extern "C" fn destroy(p: Ptr) {
        let Probe { count, nested, .. } = unsafe { p.cast::<Probe>().read() };
        if let Some(count) = unsafe { count.as_ref() } {
            count.fetch_add(1, Ordering::Relaxed);
        }
        if let Some((store, child)) = nested {
            unsafe {
                (&*(store as *const Store)).release(child);
            }
        }
    }
    unsafe fn encode(p: Ptr) -> Writer {
        let mut result = Writer::object();
        result.set(c"value", unsafe { (*p.cast::<Probe>()).value });
        result
    }
    unsafe fn decode(p: Ptr, body: Reader<'_>) {
        unsafe { (*p.cast::<Probe>()).value = body.get(c"value").unwrap() }
    }
    unsafe extern "C" fn dispatch(_handle: Ptr, p: Ptr, peer: u8) {
        unsafe {
            (*p.cast::<Probe>()).peer = peer;
        }
    }
    static TEST: [Codec; 1] = [Codec {
        size: size_of::<Probe>(),
        align: align_of::<Probe>(),
        construct,
        destroy,
        serialize: encode,
        deserialize: decode,
        execute: dispatch,
    }];

    fn sample(s: &Store, count: &AtomicUsize, nested: Option<u32>) -> u32 {
        unsafe {
            s.create(0, |p| {
                // These callbacks are deliberately reentrant.
                let _ = s.lookup(100);
                p.cast::<Probe>().write(Probe {
                    value: 101,
                    peer: 0,
                    count,
                    nested: nested.map(|id| (std::ptr::from_ref(s) as usize, id)),
                });
            })
        }
    }

    #[test]
    fn late_join_retains_only_the_current_snapshot() {
        let s = Store::new(&TEST);
        let count = AtomicUsize::new(0);
        let retained = sample(&s, &count, None);
        let mut queue = [retained, INVALID];
        assert!(!s.replace_snapshot(&mut queue, retained, 1, |_, _| true));
        assert!(!s.replace_snapshot(&mut queue, INVALID, 0, |_, _| true));
        for n in 1..=256 {
            let next = sample(&s, &count, None);
            assert!(s.replace_snapshot(&mut queue, next, 0, |_, _| true));
            s.release(next);
            assert_eq!(queue, [INVALID, next]);
            assert_eq!(s.collect(), 1);
            assert_eq!(count.load(Ordering::Relaxed), n);
            assert!(s.lookup(next).is_some());
        }
        s.release(queue[1]);
        assert_eq!(s.collect(), 1);
        assert_eq!(count.load(Ordering::Relaxed), 257);
    }

    #[test]
    fn malformed_ids_never_index_the_callback_table() {
        let s = Store::new(&TEST);
        let mut id = 0u32;
        let handle = (&raw mut id).cast();
        let mut payload = Writer::object();
        payload.set(c"value", 712u32);
        unsafe {
            deserialize(handle, &s, 1, payload.reader());
            assert_eq!(id, INVALID);
            assert_eq!(kind(&s, handle), UNKNOWN);
            assert!(data(&s, handle).is_null());
            execute(&s, handle, 42);
            deserialize(handle, &s, 0, payload.reader());
            let packet = s.outbound(&id).unwrap().packet();
            let (tag, payload) = super::super::wire::document::packet(packet.bytes(), 1).unwrap();
            assert_eq!(tag, 0);
            assert_eq!(payload.get(c"value"), Some(712u32));
            execute(&s, handle, 7);
            let body = data(&s, handle).cast::<Probe>();
            assert_eq!(((*body).value, (*body).peer), (712, 7));
            s.release(id);
            assert_eq!(s.collect(), 1);
            assert!(data(&s, handle).is_null());
            s.shutdown();
        }
    }

    #[test]
    fn counters_skip_sentinels_and_live_references_after_wrap() {
        let s = Store::new(&TEST);
        let count = AtomicUsize::new(0);
        let child = sample(&s, &count, None);
        assert_eq!(child, 1);
        s.state.lock().unwrap().last = INVALID - 2;
        assert_eq!(sample(&s, &count, None), INVALID - 1);
        let outer = sample(&s, &count, Some(child));
        assert_eq!(outer, 2);
        s.release(outer);
        assert_eq!(s.collect(), 1);
        assert_eq!(s.collect(), 1);
        assert_eq!(s.collect(), 0);
        unsafe { s.shutdown() };
        assert_eq!(count.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn concurrent_reclamation_never_collects_live_or_self_assigned_handles() {
        let store = Arc::new(Store::new(&TEST));
        let count = AtomicUsize::new(0);
        let barrier = Barrier::new(5);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let s = &store;
                let ready = &barrier;
                let count = &count;
                scope.spawn(move || {
                    ready.wait();
                    for _ in 0..2500 {
                        let mut id = sample(s, count, None);
                        let mut other = INVALID;
                        let primary = (&raw mut id).cast();
                        let second = (&raw mut other).cast();
                        unsafe {
                            s.replace(primary, primary);
                            s.replace(second, primary);
                            s.release(id);
                            let (tag, data) = s.lookup(other).unwrap();
                            assert_eq!(tag, 0);
                            assert_eq!((*data.cast::<Probe>()).value, 101);
                            s.release(other);
                        }
                    }
                });
            }
            barrier.wait();
            for _ in 0..5000 {
                store.collect();
            }
        });
        store.collect();
        assert!(store.state.lock().unwrap().messages.is_empty());
        assert_eq!(count.load(Ordering::Relaxed), 10_000);
    }
}
