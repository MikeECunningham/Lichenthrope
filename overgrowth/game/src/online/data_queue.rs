//! Queues read later by the script dispatcher, rigging and environment
//! interpolation. Copy the payload or retain the network reference before
//! returning to the decoder, which can release the original immediately.
use super::*;
use crate::{objects::movementobject::movement_object_add_angel_script_update, view::vector::Ops};

const REFERENCES: Ops = Ops::copying(
    4,
    initialize_online_message_ref_online_message_ref,
    destroy_online_message_ref_online_message_ref,
    initialize_online_message_ref_online_message_ref_3,
);

pub(crate) unsafe fn append_packet(list: Ptr, packet: Ptr) {
    unsafe { REFERENCES.list_push(list, packet, false, false) }
}

pub(crate) unsafe fn lich_data_queue(session: Ptr, state: u32, data: Ptr, persistent: bool) {
    unsafe {
        let queue = session.add(if persistent {
            ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES
        } else {
            ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES
        });
        let bytes = view::elements::<1>(data);
        // std::queue uses the ordinary deque layout. Construct in the
        // final slot. A push may move the map but never another payload.
        Ops::plain(32).deque_emplace(queue, false, |record| {
            record
                .add(ANGEL_SCRIPT_UPDATE_STATE)
                .cast::<u32>()
                .write(state);
            Ops::plain(1).init_range(
                record.add(ANGEL_SCRIPT_UPDATE_DATA),
                bytes.first,
                bytes.last,
            );
        });
    }
}

pub(crate) unsafe fn lich_actor_data(actor: Ptr, state: u32, data: Ptr) {
    // MovementObject::addAngelScriptUpdate takes an independent vector by value.
    unsafe {
        unsafe extern "C" fn free(words: Ptr) {
            unsafe { Ops::plain(4).free(words) }
        }
        let input = view::elements::<4>(data);
        let owned = std::pin::pin!(Storage::<24>::new(Some(free)));
        let copy = owned.create(|p| Ops::plain(4).init_range(p, input.first, input.last));
        movement_object_add_angel_script_update(actor, state, copy);
    }
}
