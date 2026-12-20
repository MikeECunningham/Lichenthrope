//! A Peer owns the session flags and the clock's double-ended queue.
//! Copy their contents for snapshots. During disconnection, move both
//! owners together so an erased seat cannot inherit a neighbour's state.
use super::clock_sync::SAMPLES;
use crate::Ptr;
use crate::view::{
    owners,
    tree::{lookup::Key, mutation::Ops as TreeOps},
};

pub(crate) const SIZE: usize = 152;
const FLAGS: usize = 16;
const SEND: usize = 64;
const PING: usize = 68;
const CLOCK: usize = 72;

pub(crate) unsafe fn clock(peer: Ptr) -> Ptr {
    unsafe { peer.add(CLOCK) }
}
pub(crate) unsafe fn ping(peer: Ptr) -> *mut f32 {
    unsafe { peer.add(PING).cast() }
}
pub(crate) unsafe fn pong(online: Ptr, peer: Ptr, id: u32, sent: f64, now: f64) {
    unsafe {
        let connection = peer.add(super::online::PEER_CONN_ID).read();
        super::message::outgoing::send_to_pong(online, connection, id, sent, now);
    }
}

// A session flag is a 32-bit enum followed by a bool. A map lookup passes
// just the key. Structural copies pass the beginning of an existing pair.
unsafe extern "C" fn init_flag(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(key, 4);
        dst.add(4).write(0);
    }
}
unsafe extern "C" fn copy_flag(dst: Ptr, pair: Ptr, _: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(pair, 5);
    }
}
unsafe extern "C" fn drop_flag(_: Ptr) {}
const FLAG: TreeOps = TreeOps::owned(40, 4, init_flag, drop_flag);
const FLAGS_TABLE: TreeOps = TreeOps::owned(40, 4, copy_flag, drop_flag);

pub(crate) unsafe fn flag(tree: Ptr, key: Ptr) -> Ptr {
    unsafe { FLAG.access(Key::Signed, tree, key) }
}

pub(crate) unsafe extern "C" fn init(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, SIZE);
        owners::tree(dst.add(FLAGS));
        SAMPLES.deque_init(dst.add(CLOCK));
    }
}

pub(crate) unsafe extern "C" fn destroy(peer: Ptr) {
    unsafe {
        SAMPLES.deque_release(peer.add(CLOCK));
        FLAGS_TABLE.free(peer.add(FLAGS));
    }
}

unsafe fn fields(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, FLAGS);
        dst.add(SEND)
            .copy_from_nonoverlapping(src.add(SEND), CLOCK - SEND);
    }
}

pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        fields(dst, src);
        FLAGS_TABLE.copy_init(dst.add(FLAGS), src.add(FLAGS));
        SAMPLES.deque_init(dst.add(CLOCK));
        SAMPLES.deque_replace(dst.add(CLOCK), src.add(CLOCK), false);
    }
}

pub(crate) unsafe extern "C" fn shift(dst: Ptr, src: Ptr) {
    if dst == src {
        return;
    }
    unsafe {
        fields(dst, src);
        FLAGS_TABLE.move_assign(dst.add(FLAGS), src.add(FLAGS));
        SAMPLES.deque_replace(dst.add(CLOCK), src.add(CLOCK), true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::clock_sync::{clock_sync_add_sample, clock_sync_offset};
    use crate::view::{elements, records::PEERS};

    #[test]
    fn growing_and_erasing_the_roster_preserves_flags_and_timebases() {
        unsafe {
            let mut list = [std::ptr::null_mut::<u8>(); 3];
            let mut snap = [std::ptr::null_mut::<u8>(); 3];
            let roster = list.as_mut_ptr().cast();
            let backup = snap.as_mut_ptr().cast();
            let mut key = 1i32;
            let k = (&raw mut key).cast();
            for id in 1..=20_u8 {
                let mut row = [0_u64; SIZE / 8];
                let p = row.as_mut_ptr().cast::<u8>();
                init(p);
                p.write(id);
                flag(p.add(FLAGS), k).write(id % 2);
                clock_sync_add_sample(p.add(CLOCK), 1.0, 2.0 + f64::from(id), 3.0);
                PEERS.push(roster, p);
                destroy(p);
            }
            PEERS.init_copy(backup, roster);
            // Mutating and then erasing a live peer cannot alter its snapshot.
            let removed = elements::<SIZE>(roster).get(8);
            flag(removed.add(FLAGS), k).write(0);
            clock_sync_add_sample(removed.add(CLOCK), 1.0, -23.0, 3.0);
            let mut it = removed;
            let mut found = crate::NULL;
            PEERS.erase((&raw mut found).cast(), roster, (&raw mut it).cast());
            for (rows, deleted) in [(roster, true), (backup, false)] {
                let peers = elements::<SIZE>(rows);
                assert_eq!(peers.len(), if deleted { 19 } else { 20 });
                for i in 0..peers.len() {
                    let p = peers.get(i);
                    let id = i as u8 + 1 + u8::from(deleted && i >= 8);
                    assert_eq!(p.read(), id);
                    assert_eq!(flag(p.add(FLAGS), k).read(), id % 2);
                    assert_eq!(clock_sync_offset(p.add(CLOCK)), f64::from(id));
                }
                PEERS.free(rows);
            }
        }
    }
}
