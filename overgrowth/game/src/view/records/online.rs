//! Shared record operations for the online session and its lobby.
//! Imported records keep the SDK's field offsets. No retained strings or
//! message data may point at temporaries in an incoming packet.
use super::BYTE;
use crate::{
    Ptr, text,
    view::{initial, tree::mutation::Ops as Map},
};

pub(crate) unsafe fn copy_lobby_slot(dst: Ptr, src: Ptr) {
    unsafe {
        initial::lobby_slot(dst);
        assign_lobby_slot(dst, src);
    }
}
pub(crate) unsafe fn assign_lobby_slot(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, 8); // id, order
            for field in [8, 40] {
                text::assign(dst.add(field), src.add(field));
            }
            // Team, reservation, pending team, current body and bot options.
            dst.add(72).copy_from_nonoverlapping(src.add(72), 28);
        }
    }
    dst
}
pub(crate) unsafe fn select_variant(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            text::replace(dst, src);
            text::replace(dst.add(32), src.add(32));
        }
    }
    dst
}
pub(crate) unsafe fn copy_update(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, 4);
        BYTE.init_copy(dst.add(8), src.add(8));
    }
}
pub(crate) unsafe fn assign_update(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, 4);
            BYTE.assign(dst.add(8), src.add(8));
        }
    }
    dst
}
pub(crate) unsafe fn item_snapshot(dst: Ptr, src: Ptr) -> Ptr {
    // Unmodified matrix bits and the double-precision send time.
    unsafe {
        dst.copy_from(src, 72);
    }
    dst
}
pub(crate) unsafe fn latency_sample(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        dst.copy_from(src, 12);
    }
    dst
}

// The GNU tuple is laid out in reverse member order. Lookup compares the
// original argument order (attacker, target, hit type), not the byte layout.
pub(crate) unsafe fn request(dst: Ptr, attacker: Ptr, target: Ptr, kind: Ptr) {
    unsafe {
        text::copy(dst, kind);
        dst.add(32).copy_from_nonoverlapping(target, 4);
        dst.add(36).copy_from_nonoverlapping(attacker, 4);
    }
}
unsafe extern "C" fn insert_request(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::move_to(dst, key);
        dst.add(32).copy_from_nonoverlapping(key.add(32), 8);
        dst.add(40).cast::<u32>().write(0);
    }
}
pub(crate) const REQUESTS: Map = Map::owned(80, 40, insert_request, text::destroy);

// Queue entries, connection tables and stable lobby seats must not retain
// pointers into the buffers used to decode their network messages.
use crate::{
    online::player_state,
    view::{
        element::Ops,
        nodes::{
            Array, Byte, DefaultBits, Field, Int, Ordered, Pair, Plain, Point, Text, Unassigned,
            Word, elements, record,
        },
    },
};
#[repr(transparent)]
pub(crate) struct Player([u64; 9]);
impl Field for Player {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { player_state::init(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { player_state::copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { player_state::take(p, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { player_state::destroy(p) }
    }
}

use crate::view::nodes::On;
record!(Slot,104,{
    seat:Int,order:Int,uid:Text,name:Text,team:DefaultBits<1>,reserved:Byte,
    next_team:Int,switching_body:Unassigned,observed_down:Byte,bot:On,
    ai:Int,difficulty:Int,
});
record!(Update,32,{state:Int,data:Array<1>});
record!(Cutscene,56,{
    visible:On,dialogue:Byte,hold:Byte,position:Point,dialogue_position:Point,rotation:Int,bones:Array<64>,
});
record!(Changes,168,{
    placed:Ordered<Int>,changed:Ordered<Int>,removed:Ordered<Int>,
    sky:Byte,parameters:Byte,first:Word,last:Word,
});

#[repr(transparent)]
pub(crate) struct InitialTime<const TIME: i32>(f64);
impl<const TIME: i32> Field for InitialTime<TIME> {
    const DROP: bool = false;
    unsafe fn init(p: Ptr) {
        unsafe { p.cast::<f64>().write(f64::from(TIME)) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { Word::copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { Word::take(p, src) }
    }
    unsafe fn release(_: Ptr) {}
}
record!(Presence,48,{camera:Point,editing:Byte,selection:Array<4>,ms:InitialTime<-1_000_000_000>});
record!(Override,32,{owner:Int,since:Word,limit:Word,settled:InitialTime<-1>});

#[repr(transparent)]
pub(crate) struct Identity([f32; 16]);
impl Field for Identity {
    const DROP: bool = false;
    unsafe fn init(p: Ptr) {
        unsafe { super::matrix(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { p.copy_from_nonoverlapping(src, 64) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { Self::copy(p, src) }
    }
    unsafe fn release(_: Ptr) {}
}
pub(crate) type Stream = Pair<Identity, Word>;
pub(crate) type Variant = Pair<Text, Text>;
pub(crate) type Samples = Array<40>;
pub(crate) type Socket = Plain<[u64; 19]>;
pub(crate) const SLOTS: Ops = elements::<Slot>();
pub(crate) const UPDATES: Ops = elements::<Update>();
pub(crate) const PLAYERS: Ops = elements::<Player>();
pub(crate) const SAMPLES: Ops = Ops::plain(40);

use crate::view::nodes::Entries;
// The checkpoint arrays are transient snapshots of positions and facing.
// These do not retain references to a player's live character object.
pub(crate) const BODIES: Ops = Ops::plain(20);
pub(crate) const PLACEMENTS: Ops = Ops::plain(32);
pub(crate) const MEMBERS: Ops = Ops::plain(36);
pub(crate) const CLOSURES: Ops = Ops::plain(8);
record!(Delayed,56,{connection:Int,packet:Array<1>,reliable:Byte,at:Word,lane:Int});
record!(Local,40,{name:Text,screen:DefaultBits<1>});
record!(Notification,72,{player:Int,channel:Text,payload:Text});
pub(crate) const DELAYED: Ops = elements::<Delayed>();
pub(crate) const LOCAL: Ops = elements::<Local>();
pub(crate) const MESSAGES: Ops = elements::<Notification>();
pub(crate) const REVIVES: Ops = Ops::plain(64);

// SlotView and LobbySeat borrow the strings for the duration of one
// lobby operation. Only the underlying profile above owns a string.
pub(crate) const VIEWS: Ops = Ops::plain(64);
pub(crate) const LABELS: Ops = Ops::plain(16);
pub(crate) const SEATS: Ops = Ops::plain(40);
pub(crate) const OWNERS: Ops = Ops::plain(12);

// History values own both the inverse change and the forward change.
// Reset and replay must not reuse an editor's mutable bytes as storage.
record!(Change,40,{kind:Byte,id:Int,bytes:Text});
record!(PendingEdit,40,{origin:Int,peer:Int,data:Text});
record!(Edit,56,{undo:Entries<Change>,redo:Entries<Change>,pending:Int});
pub(crate) const CHANGES: Ops = elements::<Change>();
pub(crate) const INBOX: Ops = elements::<PendingEdit>();
pub(crate) const HISTORY: Ops = elements::<Edit>();

pub(crate) const SPAWN_FIELDS: Ops = Ops::plain(20);
pub(crate) const BASES: Ops = Ops::plain(20);
pub(crate) const BLADES: Ops = Ops::plain(60);
pub(crate) const ZONES: Ops = Ops::plain(32);
pub(crate) const PINS: Ops = Ops::plain(32);

#[cfg(test)]
mod tests {
    #[test]
    fn retained_history_is_independent_of_edit_buffers() {
        use crate::view::nodes::{allocate, delete};
        unsafe {
            let record = allocate::<Edit>();
            let scratch = allocate::<Change>();
            for (direction, data) in [
                (0, b"before".as_slice()),
                (24, b"after the editor has replaced this entire group"),
            ] {
                text::assign_n(scratch.add(8), data.as_ptr().cast_mut(), data.len() as u64);
                CHANGES.push(record.add(direction), scratch);
            }
            delete::<Change>(scratch);
            let mut saved = [0u64; 7];
            let copy = saved.as_mut_ptr().cast();
            Edit::copy(copy, record);
            delete::<Edit>(record);
            for (direction, data) in [
                (0, b"before".as_slice()),
                (24, b"after the editor has replaced this entire group"),
            ] {
                let change = copy.add(direction).cast::<Ptr>().read();
                assert_eq!(crate::view::tree::lookup::bytes(change.add(8)), data);
            }
            Edit::release(copy);
        }
    }

    use super::*;
    #[test]
    fn slot_and_clock_defaults_are_live_session_defaults() {
        let mut buf = [0u64; 13];
        let p = buf.as_mut_ptr().cast();
        unsafe {
            Slot::init(p);
            assert_eq!(p.add(72).cast::<i32>().read(), 1);
            assert_eq!(p.add(84).cast::<i32>().read(), -1);
            assert_eq!(p.add(89).read(), 1);
            Slot::release(p);
            Presence::init(p);
            assert_eq!(p.add(40).cast::<f64>().read(), -1e9);
            Presence::release(p);
            Override::init(p);
            assert_eq!(p.add(24).cast::<f64>().read(), -1.);
            Stream::init(p);
            assert_eq!(p.add(60).cast::<f32>().read(), 1.);
        }
    }
}
