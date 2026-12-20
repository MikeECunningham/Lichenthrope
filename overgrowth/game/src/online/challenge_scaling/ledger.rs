//! Storage for the three ordered collections in the shared snapshot.
//! The compiler checks the layout for SDK readers. The Rust code owns
//! comparison, storage and object lifetimes, including inline string keys.
use super::*;
use crate::text;
use tree::mutation::Ops;

unsafe extern "C" fn id(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe { text::copy(dst, key) }
}

unsafe extern "C" fn new_record(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, key);
        dst.add(RECORD)
            .cast::<Encounter>()
            .write(Encounter::default());
    }
}

// A tree node has a 32-byte header, a std::string key and (for the map)
// the 32-byte repr(C) record. The key is the only nontrivial destructor.
const IDS: Ops = Ops::owned(64, 0, id, text::destroy);
const TABLE: Ops = Ops::owned(96, RECORD, new_record, text::destroy);

pub(super) unsafe fn insert(set: Ptr, key: Ptr) {
    let mut result = [0usize; 2];
    unsafe {
        IDS.insert(
            Key::Text,
            result.as_mut_ptr().cast(),
            set,
            key,
            crate::NULL,
            false,
        )
    }
}

pub(super) unsafe fn store(table: Ptr, key: Ptr, entry: Encounter) {
    unsafe {
        TABLE
            .access(Key::Text, table, key)
            .cast::<Encounter>()
            .write(entry)
    }
}

pub(super) unsafe fn clear(dst: Ptr) {
    unsafe {
        dst.cast::<Run>().write(Run::default());
        IDS.clear(dst.add(COMPLETIONS));
        IDS.clear(dst.add(WIPES));
        TABLE.clear(dst.add(ENCOUNTERS));
    }
}
