//! Campaign saves and the isolated in-memory copy used by Honour mode.
//! The SDK keeps level names, three ordered maps and a digest per level.
//! Keep the digest byte-for-byte, including when a script has yet to save
//! its changes. A structural copy also preserves map colors and ordering.
use super::TEXT;
use crate::{
    Ptr, text,
    view::{initial, tree::mutation::Ops as Map},
};
use std::cell::UnsafeCell;

const DATA: usize = 96;
const LISTS: usize = 144;
const NUMBERS: usize = 192;
const MD5: usize = 240;

unsafe extern "C" fn strings(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, entry);
        text::copy(dst.add(32), entry.add(32));
    }
}
unsafe extern "C" fn drop_strings(entry: Ptr) {
    unsafe {
        text::destroy(entry.add(32));
        text::destroy(entry);
    }
}
unsafe extern "C" fn arrays(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, entry);
        TEXT.init_copy(dst.add(32), entry.add(32));
    }
}
unsafe extern "C" fn add_array(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, key);
        dst.add(32).write_bytes(0, 24);
    }
}
unsafe extern "C" fn drop_array(entry: Ptr) {
    unsafe {
        TEXT.free(entry.add(32));
        text::destroy(entry);
    }
}
unsafe extern "C" fn number(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, entry);
        dst.add(32).copy_from_nonoverlapping(entry.add(32), 4);
    }
}

// The node header takes 32 bytes. Access constructs a default value after
// its key, whereas a structural copy receives a complete entry.
pub(super) const STRINGS: Map = Map::owned(96, 32, strings, drop_strings);
const ARRAYS: Map = Map::owned(88, 32, arrays, drop_array);
pub(crate) const ARRAY_ACCESS: Map = Map::owned(88, 32, add_array, drop_array);
pub(crate) const INTEGERS: Map = Map::owned(72, 32, number, text::destroy);

pub(crate) unsafe extern "C" fn release(level: Ptr) {
    unsafe {
        INTEGERS.free(level.add(NUMBERS));
        ARRAYS.free(level.add(LISTS));
        STRINGS.free(level.add(DATA));
        for offset in [64, 32, 0] {
            text::destroy(level.add(offset));
        }
    }
}

unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        for offset in [0, 32, 64] {
            text::copy(dst.add(offset), src.add(offset));
        }
        STRINGS.copy_init(dst.add(DATA), src.add(DATA));
        ARRAYS.copy_init(dst.add(LISTS), src.add(LISTS));
        INTEGERS.copy_init(dst.add(NUMBERS), src.add(NUMBERS));
        dst.add(MD5).copy_from_nonoverlapping(src.add(MD5), 16);
    }
}
unsafe extern "C" fn assign(dst: Ptr, src: Ptr) {
    if dst == src {
        return;
    }
    unsafe {
        for offset in [0, 32, 64] {
            text::assign(dst.add(offset), src.add(offset));
        }
        STRINGS.copy_assign(dst.add(DATA), src.add(DATA));
        ARRAYS.copy_assign(dst.add(LISTS), src.add(LISTS));
        INTEGERS.copy_assign(dst.add(NUMBERS), src.add(NUMBERS));
        dst.add(MD5).copy_from_nonoverlapping(src.add(MD5), 16);
    }
}
// SavedLevel@ is an uncounted script handle. A lookup can append records
// while a script still owns a reference to an earlier one. Each 256-byte
// record (including self-referential strings and trees) lives in its own
// allocation. Only its owner moves when the ordered collection grows.
struct Record(Box<UnsafeCell<[u64; 32]>>);

impl Record {
    fn ptr(&self) -> Ptr {
        self.0.get().cast()
    }

    fn new() -> Self {
        let storage = Box::new(UnsafeCell::new([0; 32]));
        unsafe { initial::saved_level(storage.get().cast()) };
        Self(storage)
    }

    fn key(&self) -> [&[u8]; 3] {
        [0, 32, 64].map(|i| unsafe { text::bytes(self.ptr().add(i)) })
    }
}

impl Clone for Record {
    fn clone(&self) -> Self {
        let storage = Box::new(UnsafeCell::new([0; 32]));
        unsafe { copy(storage.get().cast(), self.ptr()) };
        Self(storage)
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        unsafe { release(self.ptr()) };
    }
}

#[derive(Default, Clone)]
struct Collection {
    live: Vec<Record>,
    // During rollback a script may still have a handle into a later tick.
    // Hide its record until the same key is requested again.
    retired: Vec<Record>,
}

// The first 24 bytes of SaveFile used to hold an inline vector header.
// A zeroed file must remain an empty file, including in the engine singleton.
#[derive(Default, Clone)]
#[repr(transparent)]
pub(crate) struct Records(Option<Box<Collection>>);

const _: () = assert!(size_of::<Records>() <= 24 && align_of::<Records>() <= 8);

impl Records {
    fn live(&self) -> &[Record] {
        self.0.as_deref().map_or(&[], |c| c.live.as_slice())
    }

    pub(crate) fn iter(&self) -> impl ExactSizeIterator<Item = Ptr> + '_ {
        self.live().iter().map(Record::ptr)
    }

    pub(crate) fn find(&self, key: [&[u8]; 3]) -> Option<Ptr> {
        self.live().iter().find(|r| r.key() == key).map(Record::ptr)
    }

    pub(crate) fn append(&mut self, key: [&[u8]; 3]) -> Ptr {
        let c = self.0.get_or_insert_default();
        let record = if let Some(i) = c.retired.iter().position(|r| r.key() == key) {
            c.retired.swap_remove(i)
        } else {
            let record = Record::new();
            for (i, b) in [0, 32, 64].into_iter().zip(key) {
                unsafe {
                    text::assign_n(record.ptr().add(i), b.as_ptr().cast_mut(), b.len() as u64)
                };
            }
            record
        };
        let address = record.ptr();
        c.live.push(record);
        address
    }

    pub(crate) fn get(&mut self, key: [&[u8]; 3]) -> Ptr {
        self.find(key).unwrap_or_else(|| self.append(key))
    }

    // Restore one campaign in its saved order, leaving all unrelated
    // records in place. Reuse matching handles, including on rewind.
    pub(crate) fn restore(&mut self, campaign: &[u8], saved: Self) {
        let c = self.0.get_or_insert_default();
        let mut next = saved.0.unwrap_or_default().live.into_iter();
        let mut old = std::mem::take(&mut c.live);
        let mut order = Vec::with_capacity(old.len());
        for record in old.drain(..) {
            if record.key()[0] == campaign {
                c.retired.push(record);
                if let Some(replacement) = next.next() {
                    order.push((true, replacement));
                }
            } else {
                order.push((false, record));
            }
        }
        order.extend(next.map(|r| (true, r)));
        for (restoring, mut value) in order {
            if restoring && let Some(i) = c.retired.iter().position(|r| r.key() == value.key()) {
                let record = c.retired.swap_remove(i);
                unsafe { assign(record.ptr(), value.ptr()) };
                value = record;
            }
            c.live.push(value);
        }
        for r in &c.retired {
            unsafe {
                crate::game::savefile::saved_level_clear_data(r.ptr());
                r.ptr().add(MD5).write_bytes(0, 16);
            }
        }
    }
}

/// The caller holds exclusive access to a live SaveFile on the game thread.
pub(crate) unsafe fn records<'a>(file: Ptr) -> &'a mut Records {
    unsafe { &mut *file.cast::<Records>() }
}

pub(crate) unsafe fn release_records(file: Ptr) {
    unsafe { file.cast::<Records>().drop_in_place() }
}

pub(crate) unsafe fn init_file(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 64);
        text::empty(dst.add(24));
    }
}

#[unsafe(export_name = "lich_game_savefile_script_save_file_assign")]
pub(crate) unsafe extern "C" fn assign_file(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            *records(dst) = records(src).clone();
            text::assign(dst.add(24), src.add(24));
            // The loaded version is a uint16 followed by the queued-write bit.
            dst.add(56).copy_from_nonoverlapping(src.add(56), 3);
        }
    }
    dst
}

/// Preserve the on-disk campaign state while playing in Honour mode.
/// The snapshot must also keep a queued write, even if the active game
/// mutates its own save records before returning to the lobby.
pub(crate) unsafe fn backup(src: Ptr) -> Ptr {
    unsafe {
        let dst = crate::view::allocations::new_scalar::<64>();
        *records(dst) = records(src).clone();
        text::copy(dst.add(24), src.add(24));
        dst.add(56).copy_from_nonoverlapping(src.add(56), 3);
        dst
    }
}
pub(crate) unsafe fn restore(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            *records(dst) = std::mem::take(records(src));
            text::replace(dst.add(24), src.add(24));
            dst.add(56).copy_from_nonoverlapping(src.add(56), 3);
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::allocations;

    #[test]
    fn campaign_handles_survive_appends_rewind_and_rejoining_the_timeline() {
        let mut records = Records::default();
        let campaign: [&[u8]; 3] = [b"story", b"linear_campaign", b""];
        let intro: [&[u8]; 3] = [b"story", b"linear_campaign", b"intro"];
        let global: [&[u8]; 3] = [b"", b"global", b""];
        let first = records.get(campaign);
        let snapshot = records.clone();
        let level = records.get(intro);
        for i in 0..256 {
            records.get([b"", b"", format!("world {i}").as_bytes()]);
        }
        let settings = records.get(global);
        assert_eq!(records.get(campaign), first);
        assert_eq!(records.get(intro), level);
        unsafe {
            first.add(MD5).write(1);
            level.add(MD5).write(2);
        }
        records.restore(b"story", snapshot);
        assert_eq!(records.find(campaign), Some(first));
        assert_eq!(records.find(global), Some(settings));
        assert!(records.find(intro).is_none());
        assert_eq!(records.get(intro), level);
        unsafe {
            assert_eq!(first.add(MD5).read(), 0);
            assert_eq!(level.add(MD5).read(), 0);
        }
    }

    #[test]
    fn honour_restores_prior_file_and_queued_write_after_live_data_was_cleared() {
        let mut file = [0u64; 8];
        let p = file.as_mut_ptr().cast::<u8>();
        let path = c"/disposable/long/path/for/this/test";
        unsafe {
            init_file(p);
            for key in [b"a", b"b", b"c"] {
                records(p).append([b"", b"", key]);
            }
            text::assign_c(
                records(p).iter().nth(1).unwrap(),
                c"saved before entering the game".as_ptr().cast_mut().cast(),
            );
            text::assign_c(p.add(24), path.as_ptr().cast_mut().cast());
            p.add(56).cast::<u16>().write(17);
            p.add(58).write(1);
            let copy = backup(p);
            *records(p) = Records::default();
            text::assign_c(p.add(24), c"other".as_ptr().cast_mut().cast());
            p.add(56).write_bytes(0, 3);
            restore(p, copy);
            allocations::save::delete(copy);
            assert_eq!(
                text::bytes(records(p).iter().nth(1).unwrap()),
                b"saved before entering the game"
            );
            assert_eq!(text::bytes(p.add(24)), path.to_bytes());
            assert_eq!(p.add(56).cast::<u16>().read(), 17);
            assert_eq!(p.add(58).read(), 1);
            allocations::destroy_save(p);
        }
    }
}
