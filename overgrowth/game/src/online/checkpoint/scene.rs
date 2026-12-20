//! The animation, co-op and physics tables used by an active level.
//! The archive stores values in comparator order, never SDK tree links.
use super::{Archive, Flag, Format, List, Map, Name, Result, Wide, Word, Words, record};
use crate::{Ptr, view::hash};
use std::{collections::BTreeMap, ffi::c_void};

mod runtime;
pub use runtime::*;
mod vectors;
pub use vectors::SequenceKind;

// Omit the four bytes of padding before the timestamp and after the vitals.
record!(Revive(64, 8) {0 => Words<7>, 32 => Wide, 40 => Word, 44 => Words<4>});

/// # Safety
/// Pass the live co-op revival queue, exclusive on restore.
pub unsafe fn revives(p: *mut c_void, a: &mut impl Archive) -> Result<()> {
    unsafe { List::<Revive>::visit(p.cast(), a) }
}

record!(SoftBone(104, 8) {
    0 => Name, 32 => Words<6>, 56 => Flag, 60 => Words<4>, 80 => List<Word>,
});

/// Transfer a rig's secondary bone motion and extra bone indices.
///
/// # Safety
/// Pass the live rig's soft_ik_bones vector, exclusive on restore.
pub unsafe fn soft_bones(p: *mut c_void, a: &mut impl Archive) -> Result<()> {
    unsafe { List::<SoftBone>::visit(p.cast(), a) }
}

record!(Cutscene(56, 8) {
    0 => Flag, 1 => Flag, 2 => Flag,  // visible, dialogue control, hold
    4 => Words<3>, 16 => Words<3>, 28 => Word, // two positions and facing
    32 => List<Words<16>>, // bone matrices
});

macro_rules! ordered {
    ($name:ident, $key:ty, $value:ty) => {
        /// Transfer one complete table, staging restored nodes before publication.
        ///
        /// # Safety
        /// The field must be the named live scene table, exclusively borrowed
        /// for a restore. The SDK layout checks apply to all keys and values.
        pub unsafe fn $name(p: *mut c_void, a: &mut impl Archive) -> Result<()> {
            unsafe { Map::<$key, $value, true>::visit(p.cast(), a) }
        }
    };
}
ordered!(regroup, Word, Words<0>);
ordered!(cutscene, Word, Cutscene);
ordered!(blend, Name, Word);
ordered!(offsets, Word, Words<16>);
// Relative ID, two weights, one 28-byte BoneTransform, one 64-byte matrix.
ordered!(weapon_pose, Word, Words<26>);

/// Obtain the query cache without exporting a physics pointer to the archive.
///
/// # Safety
/// The argument must be the hull shape cache of a live BulletWorld. Entries
/// returned here are borrowed until the next cache mutation.
pub unsafe fn hulls(p: *mut c_void, prefix: &[u8]) -> Result<BTreeMap<Vec<u8>, *mut c_void>> {
    let mut pointers = BTreeMap::new();
    let mut invalid = false;
    unsafe {
        Map::<Name, Wide>::entries(p.cast(), |name, slot| {
            let key = crate::text::bytes(name);
            if key.starts_with(prefix) {
                let item = slot.cast::<Ptr>().read();
                invalid |= item.is_null() || pointers.insert(key.to_owned(), item.cast()).is_some();
            }
        });
    }
    if invalid {
        return Err("invalid named physics object");
    }
    Ok(pointers)
}

unsafe extern "C" fn ground_entry(pair: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        pair.cast::<i32>().write(key.cast::<i32>().read());
        pair.add(4).write_bytes(0, 12);
    }
}
unsafe extern "C" fn plain(_: Ptr) {}
const GROUND: hash::mutation::Ops = hash::mutation::Ops::owned(24, 4, ground_entry, plain);

/// A co-op actor can have a remembered safe position even while airborne.
/// Save signed actor IDs in order. Preserve the host's current bucket capacity
/// on restore, as the regular co-op clear and insert operations do.
///
/// # Safety
/// Pass the live Online::last_safe_ground field. All access must be exclusive
/// on restore. The map must not change during recording.
pub unsafe fn safe_ground(p: *mut c_void, a: &mut impl Archive) -> Result<()> {
    let map = p.cast();
    let count = u32::try_from(unsafe { hash::size(map) }).map_err(|_| "safe ground overflow")?;
    let n = a.word(count)? as usize;
    if n > 1 << 20 {
        return Err("oversized safe ground table");
    }
    unsafe {
        if a.reading() {
            let mut rows = Vec::<(i32, [u8; 12])>::with_capacity(n);
            for _ in 0..n {
                let id = a.word(0)? as i32;
                if rows.last().is_some_and(|prev| prev.0 >= id) {
                    return Err("invalid checkpoint key order");
                }
                let mut position = [0; 12];
                a.region(position.as_mut_ptr(), position.len())?;
                rows.push((id, position));
            }
            GROUND.clear(map);
            for (mut id, position) in rows {
                let cell = GROUND.access(hash::Key::Signed, map, (&raw mut id).cast());
                cell.cast::<[u8; 12]>().write(position);
            }
        } else {
            let mut rows = Vec::with_capacity(n);
            hash::entries(map, |pair| {
                rows.push((pair.cast::<i32>().read(), pair.add(4)))
            });
            if rows.len() != n {
                return Err("table changed during checkpoint");
            }
            rows.sort_unstable_by_key(|row| row.0);
            for (id, value) in rows {
                a.word(id as u32)?;
                a.region(value, 12)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Storage,
        parameters::{Archive as _, Tape},
        view::owners,
    };

    unsafe extern "C" fn release(p: Ptr) {
        unsafe { GROUND.release(p) }
    }

    #[test]
    fn signed_positions_use_id_order_and_publish_only_complete_restores() {
        let mut bytes = Tape::default();
        let ids = [-10, -3, 0, 1, 2, 17, 255, 256, 1_000_000];
        bytes.word(ids.len() as u32).unwrap();
        for &id in &ids {
            bytes.word(id as u32).unwrap();
            for axis in 0..3 {
                bytes.word((id + axis) as u32).unwrap();
            }
        }
        unsafe {
            let guard = std::pin::pin!(Storage::<56>::new(Some(release)));
            let p = guard.create(|p| owners::chain(p));
            let verify = || {
                let mut tape = Tape::default();
                safe_ground(p.cast(), &mut tape).unwrap();
                assert_eq!(tape.bytes, bytes.bytes);
            };
            // Populate a different hash chain from the one produced by load.
            for mut id in ids.into_iter().rev() {
                let pos = GROUND.access(hash::Key::Signed, p, (&raw mut id).cast());
                pos.cast::<[i32; 3]>().write([id, id + 1, id + 2]);
            }
            verify();
            for n in 0..bytes.bytes.len() {
                assert!(safe_ground(p.cast(), &mut Tape::from(&bytes.bytes[..n])).is_err());
            }
            let mut duplicate = bytes.bytes.clone();
            duplicate.copy_within(4..8, 20);
            assert!(safe_ground(p.cast(), &mut Tape::from(&duplicate)).is_err());
            verify();
            safe_ground(p.cast(), &mut Tape::from(&[0; 4])).unwrap();
            assert!(hash::empty(p));
            safe_ground(p.cast(), &mut Tape::from(&bytes.bytes)).unwrap();
            verify();
        }
    }
}
