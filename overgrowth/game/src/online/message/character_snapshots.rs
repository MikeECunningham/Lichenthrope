//! Online/Message/character_snapshots from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/character_snapshots.rs"]
mod ffi;
use super::wire;
use crate::{
    Ptr,
    view::{self, owners, records::BYTE},
};

// OnlineMessageBase followed by the owning byte vector. The SDK registers
// both complete and base object constructor symbols.
const CHARACTER_SNAPSHOTS_RECORDS: usize = 8;
unsafe extern "C" fn init(this: Ptr) {
    unsafe {
        this.cast::<bool>().write(false);
        this.add(4).cast::<i32>().write(1); // LEVEL_TRANSIENT
        owners::vector(this.add(CHARACTER_SNAPSHOTS_RECORDS));
    }
}

// OnlineMessages::CharacterSnapshots::Serialize
pub(crate) unsafe fn character_snapshots_serialize(object: Ptr) -> wire::Writer {
    unsafe {
        let records: Ptr = object.add(CHARACTER_SNAPSHOTS_RECORDS);
        let span = view::elements::<1>(records);
        let mut writer = wire::Writer::object();
        let bytes = if span.len() == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(span.first, span.len() as usize)
        };
        writer.blob(c"r", bytes);
        writer
    }
}

// OnlineMessages::CharacterSnapshots::Deserialize
pub(crate) unsafe fn character_snapshots_deserialize(object: Ptr, data: wire::Reader<'_>) {
    unsafe {
        let records: Ptr = object.add(CHARACTER_SNAPSHOTS_RECORDS);
        BYTE.clear(records);
        if let Some(bytes) = data.blob(c"r").filter(|x| !x.is_empty()) {
            BYTE.append_bytes(records, bytes);
        }
    }
}

// OnlineMessages::CharacterSnapshots::Execute
pub(crate) unsafe extern "C" fn character_snapshots_execute(
    _ref_value: Ptr,
    object: Ptr,
    peer: u8,
) {
    unsafe {
        let cs: Ptr = object;
        ffi::online_receive_snapshots(
            ffi::online_instance(),
            peer,
            view::elements::<1>(cs.add(CHARACTER_SNAPSHOTS_RECORDS)).first,
            view::elements::<1>(cs.add(CHARACTER_SNAPSHOTS_RECORDS)).len(),
        );
    }
}

// OnlineMessages::CharacterSnapshots::Construct
pub(crate) unsafe extern "C" fn character_snapshots_construct(mem: Ptr) -> Ptr {
    unsafe {
        init(mem);
    }
    mem
}

// OnlineMessages::CharacterSnapshots::Destroy
pub(crate) unsafe extern "C" fn character_snapshots_destroy(object: Ptr) {
    unsafe { BYTE.free(object.add(CHARACTER_SNAPSHOTS_RECORDS)) }
}

/// Construct in the message store. The packet builder can reuse its
/// bundle immediately after this single copy.
pub(super) unsafe fn from_slice(payload: Ptr, bytes: &[u8]) {
    unsafe {
        character_snapshots_construct(payload);
        BYTE.append_bytes(payload.add(CHARACTER_SNAPSHOTS_RECORDS), bytes);
    }
}
