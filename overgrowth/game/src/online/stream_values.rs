//! Long-lived history for captures and replays of remote poses. One
//! history per actor, never per connection. The map node participates in
//! the SDK session's normal level change, authority transfer and teardown.
use crate::{
    NULL, Ptr,
    movement::Vec3,
    snapshot::{self, Vitals, frame},
    streaming,
    view::{
        self,
        hash::{Key, mutation::Ops},
        records::{BYTE, WORD},
    },
};
use std::mem::{MaybeUninit, offset_of, size_of};

#[repr(C)]
pub(crate) struct Encoded {
    full: [Ptr; 3],
    lite: [Ptr; 3],
    pub(crate) stamp: u32,
    pub(crate) hash: u64,
    pub(crate) position: Vec3,
    pub(crate) owner: u32,
    pub(crate) version: i32,
    pub(crate) target: i32,
    pub(crate) attacker: i32,
    pub(crate) player: bool,
}

#[repr(C)]
pub(crate) struct History {
    captures: i32,
    previous: [Ptr; 3],
    last: [MaybeUninit<u8>; frame::WIDTH],
    has_last: bool,
    vitals: Vitals,
    pub(crate) version: i32,
    idle: bool,
}

const _: () = {
    assert!(size_of::<Encoded>() == 96 && offset_of!(Encoded, version) == 80);
    assert!(size_of::<History>() == 320 && offset_of!(History, last) == 32);
    assert!(offset_of!(History, vitals) == 228 && offset_of!(History, idle) == 312);
};

// The unordered_map node starts with its chain pointer, followed by
// pair<const int, T>. Keys are 32 bits, both values have 8-byte alignment.
const MAPPED: usize = 8;
pub(crate) const ENCODED: Ops = Ops::owned(
    8 + MAPPED + size_of::<Encoded>(),
    MAPPED,
    new_record,
    drop_record,
);
pub(crate) const HISTORY: Ops = Ops::owned(
    8 + MAPPED + size_of::<History>(),
    MAPPED,
    new_history,
    drop_history,
);

unsafe extern "C" fn new_record(pair: Ptr, id: Ptr, _: Ptr) {
    unsafe {
        pair.cast::<i32>().write(id.cast::<i32>().read());
        pair.add(MAPPED).cast::<Encoded>().write(Encoded {
            full: [NULL; 3],
            lite: [NULL; 3],
            stamp: 0,
            hash: 0,
            position: Vec3::ZERO,
            owner: 0,
            version: 0,
            target: -1,
            attacker: -1,
            player: false,
        });
    }
}
unsafe extern "C" fn drop_record(pair: Ptr) {
    unsafe {
        let record = &mut *pair.add(MAPPED).cast::<Encoded>();
        BYTE.free(record.lite.as_mut_ptr().cast());
        BYTE.free(record.full.as_mut_ptr().cast());
    }
}
unsafe extern "C" fn new_history(pair: Ptr, id: Ptr, _: Ptr) {
    unsafe {
        pair.cast::<i32>().write(id.cast::<i32>().read());
        let h = pair.add(MAPPED).cast::<History>();
        h.write(History {
            captures: 0,
            previous: [NULL; 3],
            last: [MaybeUninit::uninit(); frame::WIDTH],
            has_last: false,
            vitals: Vitals::default(),
            version: 0,
            idle: false,
        });
        frame::init((&raw mut (*h).last).cast());
    }
}
unsafe extern "C" fn drop_history(pair: Ptr) {
    unsafe {
        let h = &mut *pair.add(MAPPED).cast::<History>();
        frame::drop_frame(h.last.as_mut_ptr().cast());
        WORD.free(h.previous.as_mut_ptr().cast());
    }
}

impl History {
    pub(crate) unsafe fn entry<'a>(map: Ptr, mut id: i32) -> &'a mut Self {
        unsafe {
            &mut *HISTORY
                .access(Key::Signed, map, (&raw mut id).cast())
                .cast::<Self>()
        }
    }
    pub(crate) unsafe fn disown(map: Ptr, mut id: i32) {
        unsafe {
            if let Some(p) = Key::Signed.pair(map, (&raw mut id).cast()) {
                (*p.add(MAPPED).cast::<Self>()).has_last = false;
            }
        }
    }

    /// Returns false when the actor can skip this send. Compare with the
    /// last pose sent, not the most recent capture, so slow motion adds up.
    pub(crate) unsafe fn changed(&mut self, f: Ptr) -> bool {
        unsafe {
            let owner = f.add(frame::MORPHS_AT);
            let morphs = view::elements::<12>(owner).write_slice();
            let sent = self.previous.as_mut_ptr().cast();
            let mut initial = i32::MIN;
            WORD.resize_repeat(sent, 2 * morphs.len() as u64, (&raw mut initial).cast());
            let previous = view::elements::<8>(sent).write_slice();
            let (kept, refresh) = streaming::morph_changes(&mut self.captures, morphs, previous);
            let last = self.last.as_mut_ptr().cast();
            if !refresh
                && kept == 0
                && self.has_last
                && snapshot::similar(&frame::borrow(f), &frame::borrow(last), 0.01, 0.026)
            {
                self.idle = true;
                return false;
            }
            let mut root = frame::root(f);
            root.resumed = std::mem::take(&mut self.idle);
            frame::apply(f, root);
            frame::assign(last, f);
            frame::MORPHS.clear(last.add(frame::MORPHS_AT));
            self.has_last = true;
            frame::MORPHS.resize(owner, kept as u64);
            root.has_morphs = kept > 0;
            frame::apply(f, root);
            if !snapshot::same_vitals(&root.vitals, &self.vitals) {
                self.vitals = root.vitals;
                self.version = self.version.wrapping_add(1);
            }
            true
        }
    }
}

impl Encoded {
    pub(crate) unsafe fn entry<'a>(map: Ptr, mut id: i32) -> &'a mut Self {
        unsafe {
            &mut *ENCODED
                .access(Key::Signed, map, (&raw mut id).cast())
                .cast::<Self>()
        }
    }
    pub(crate) unsafe fn find<'a>(map: Ptr, mut id: i32) -> Option<&'a Self> {
        unsafe {
            Key::Signed
                .pair(map, (&raw mut id).cast())
                .map(|p| &*p.add(MAPPED).cast::<Self>())
        }
    }
    pub(crate) fn bytes(&self, lite: bool) -> &[u8] {
        let header = if lite { &self.lite } else { &self.full };
        unsafe { view::elements::<1>(header.as_ptr().cast_mut().cast()).read_slice() }
    }
    fn clear(&mut self) -> (Ptr, Ptr) {
        let full = self.full.as_mut_ptr().cast();
        let lite = self.lite.as_mut_ptr().cast();
        unsafe {
            BYTE.clear(full);
            BYTE.clear(lite);
        }
        (full, lite)
    }
    pub(crate) fn relay(&mut self, decoded: &snapshot::View, wire: &[u8], hash: u64) {
        let (full, _) = self.clear();
        unsafe {
            BYTE.append_bytes(full, wire);
        }
        self.hash = hash;
        self.stamp = decoded.root.src_ms;
        self.position = decoded.root.position;
        if decoded.root.vitals.valid {
            self.target = decoded.root.vitals.target;
            self.attacker = decoded.root.vitals.attacked_by;
        }
    }
    pub(crate) unsafe fn encode(&mut self, f: Ptr, rig: Ptr, host: bool) -> i32 {
        unsafe {
            let root = frame::root(f);
            let (full, lite) = self.clear();
            let lite = if host && root.vitals.valid {
                lite
            } else {
                NULL
            };
            let positions = frame::encode(f, rig, full, lite);
            self.target = if root.vitals.valid {
                root.vitals.target
            } else {
                -1
            };
            self.attacker = if root.vitals.valid {
                root.vitals.attacked_by
            } else {
                -1
            };
            self.stamp = root.src_ms;
            // Exclude the two leading u32 fields (actor id and clock).
            self.hash = snapshot::hash(&self.bytes(false)[8..]);
            positions
        }
    }
}

// std::map<std::pair<PeerID,CommonObjectID>,StreamSent>. The peer byte
// precedes a 32-bit actor id at offset 4. Neither padding nor the raw
// address participates in the key or ordering.
use crate::view::tree::{lookup::Key as TreeKey, mutation::Ops as TreeOps};
use streaming::{Cursor, Cursors};
pub(crate) const CURSORS: TreeOps =
    TreeOps::owned(32 + 8 + size_of::<Cursor>(), 8, new_cursor, drop_cursor);
const _: () = {
    assert!(size_of::<Cursor>() == 40 && offset_of!(Cursor, vitals_ms) == 32);
};
unsafe extern "C" fn new_cursor(pair: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        pair.copy_from_nonoverlapping(key, 8);
        pair.add(8).cast::<Cursor>().write(Cursor::fresh());
    }
}
unsafe extern "C" fn drop_cursor(_: Ptr) {}

pub(crate) struct DeliveryHistory(Ptr);
impl DeliveryHistory {
    /// The session lends its cursor tree exclusively until the next send.
    pub(crate) unsafe fn new(tree: Ptr) -> Self {
        Self(tree)
    }
}
impl Cursors for DeliveryHistory {
    fn get(&mut self, peer: u8, id: i32) -> &mut Cursor {
        let mut key = [i32::from(peer), id];
        unsafe {
            &mut *CURSORS
                .access(TreeKey::ByteInt, self.0, key.as_mut_ptr().cast())
                .cast::<Cursor>()
        }
    }
}

impl DeliveryHistory {
    fn remove_matching(&mut self, mut matches: impl FnMut(u8, i32) -> bool) {
        use crate::view::tree;
        unsafe {
            let (mut it, mut end) = (NULL, NULL);
            let p = (&raw mut it).cast();
            tree::begin(p, self.0);
            tree::end((&raw mut end).cast(), self.0);
            while view::cursor(p) != end {
                let key = tree::value(p);
                if matches(*key, key.add(4).cast::<i32>().read()) {
                    // Detach returns the successor, including when it
                    // rebalances the old node's right subtree.
                    CURSORS.erase(p, self.0, p);
                } else {
                    tree::next(p);
                }
            }
        }
    }
    pub(crate) fn remove_actor(&mut self, id: i32) {
        self.remove_matching(|_, actor| actor == id);
    }
    pub(crate) fn disconnect(&mut self, id: u8) {
        self.remove_matching(|peer, _| peer == id);
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    use super::*;
    use crate::view::owners;
    crate::diagnostics::suite!(
        "Stream ownership",
        cumulative_motion_breaks_idle_and_handoff_forces_capture,
        rehash_preserves_full_and_lite_and_resets_on_remove,
        rejoining_peer_and_replaced_actor_both_get_new_cursors,
    );

    #[cfg_attr(test, test)]
    fn cumulative_motion_breaks_idle_and_handoff_forces_capture() {
        unsafe {
            let mut heap = [0usize; 7];
            let table = heap.as_mut_ptr().cast();
            owners::chain(table);
            let mut scratch = [0usize; frame::WIDTH / 8];
            let f = scratch.as_mut_ptr().cast();
            frame::init(f);
            let h = History::entry(table, 7);
            assert!(h.changed(f));
            assert!(!frame::root(f).resumed);
            let mut root = frame::root(f);
            for i in 1..=3 {
                root.position.0 = i as f32 * 0.004;
                frame::apply(f, root);
                assert_eq!(h.changed(f), i == 3);
            }
            assert!(frame::root(f).resumed);
            root.vitals.valid = true;
            frame::apply(f, root);
            assert!(h.changed(f));
            assert_eq!(h.version, 1);
            assert!(!h.changed(f));
            History::disown(table, 7);
            assert!(History::entry(table, 7).changed(f));
            assert_eq!(History::entry(table, 7).version, 1);
            History::disown(table, 8);
            let mut absent = 8i32;
            assert!(Key::Signed.pair(table, (&raw mut absent).cast()).is_none());
            HISTORY.release(table);
            frame::drop_frame(f);
        }
    }

    #[cfg_attr(test, test)]
    fn rehash_preserves_full_and_lite_and_resets_on_remove() {
        unsafe {
            let mut heap = [0usize; 7];
            let table = heap.as_mut_ptr().cast();
            owners::chain(table);
            let mut scratch = [0usize; frame::WIDTH / 8];
            let f = scratch.as_mut_ptr().cast();
            frame::init(f);
            for id in -200..240 {
                let mut root = frame::root(f);
                root.id = id;
                root.vitals.valid = true;
                root.vitals.target = id + 1;
                frame::apply(f, root);
                let record = Encoded::entry(table, id);
                record.encode(f, NULL, true);
                assert!(record.bytes(false).len() > record.bytes(true).len());
            }
            for mut id in -200i32..240 {
                let record = Encoded::find(table, id).unwrap();
                assert_eq!(record.target, id + 1);
                for lite in [false, true] {
                    assert_eq!(record.bytes(lite)[..4], id.to_le_bytes());
                }
                assert_eq!(record.hash, snapshot::hash(&record.bytes(false)[8..]));
                assert_eq!(ENCODED.erase(Key::Signed, table, (&raw mut id).cast()), 1);
                assert!(Encoded::find(table, id).is_none());
                let record = Encoded::entry(table, id);
                assert!(record.bytes(false).is_empty() && record.bytes(true).is_empty());
                assert_eq!(record.target, -1);
            }
            ENCODED.release(table);
            frame::drop_frame(f);
        }
    }

    #[cfg_attr(test, test)]
    fn rejoining_peer_and_replaced_actor_both_get_new_cursors() {
        unsafe {
            let mut storage = [0usize; 6];
            let tree = storage.as_mut_ptr().cast();
            owners::tree(tree);
            let mut state = DeliveryHistory::new(tree);
            for peer in [0, 5, 255, 2] {
                for id in -50..82 {
                    state.get(peer, id).source_ms = 900;
                }
            }
            state.disconnect(5);
            state.remove_actor(0);
            state.disconnect(255);
            assert_eq!(view::tree::size(tree), 2 * 131);
            for peer in [0, 5, 255, 2] {
                for id in -50..82 {
                    let reset = peer == 255 || peer == 5 || id == 0;
                    assert_eq!(state.get(peer, id).source_ms, if reset { 0 } else { 900 });
                }
            }
            CURSORS.clear(tree);
            assert!(view::tree::empty(tree));
        }
    }
}
