//! Asset/assetmanager.h. The backing table can grow during recursive loads.
//! Keep an ID or an index across loader calls. Re-read addresses after them.
//! A partially initialized entry is only accessed through raw field pointers.
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0

use super::*;
use std::cmp::Ordering;
use std::mem::offset_of;

pub(super) const PATH_SIZE: usize = 2048;

#[repr(C)]
pub(super) struct Entry {
    pub id: u32,
    pub hold: u32,
    pub flags: u32,
    pub count: u16,
    pub modified: i64,
    pub attempts: u32,
    pub kind: u32,
    pub name: Ptr,
    pub asset: Ptr,
    pub state: u32,
    pub path: [u8; PATH_SIZE],
    pub warning: bool,
}

const _: () = {
    assert!(size_of::<Entry>() == 2104);
    assert!(offset_of!(Entry, id) == ASSET_INSTANCE_COUNTER_ID);
    assert!(offset_of!(Entry, hold) == ASSET_INSTANCE_COUNTER_HOLD_LOAD_MASK);
    assert!(offset_of!(Entry, flags) == ASSET_INSTANCE_COUNTER_LOAD_FLAGS);
    assert!(offset_of!(Entry, count) == ASSET_INSTANCE_COUNTER_COUNT);
    assert!(offset_of!(Entry, modified) == 16);
    assert!(offset_of!(Entry, attempts) == ASSET_INSTANCE_COUNTER_DEALLOCATE_ATTEMPTS);
    assert!(offset_of!(Entry, kind) == ASSET_INSTANCE_COUNTER_TYPE);
    assert!(offset_of!(Entry, name) == 32);
    assert!(offset_of!(Entry, asset) == ASSET_INSTANCE_COUNTER_ASSET);
    assert!(offset_of!(Entry, state) == ASSET_INSTANCE_COUNTER_LOAD_STATE);
    assert!(offset_of!(Entry, path) == ASSET_INSTANCE_COUNTER_REL_NAME);
    assert!(offset_of!(Entry, warning) == ASSET_INSTANCE_COUNTER_LOAD_WARNING);
};

#[inline]
pub(super) unsafe fn count(manager: Ptr) -> usize {
    unsafe {
        manager
            .add(ASSET_MANAGER_ASSET_LIST_COUNT)
            .cast::<usize>()
            .read()
    }
}

#[inline]
pub(super) unsafe fn entry(manager: Ptr, at: usize) -> *mut Entry {
    unsafe {
        manager
            .add(ASSET_MANAGER_ASSET_LIST)
            .cast::<*mut Entry>()
            .read()
            .add(at)
    }
}

// Read the manager key, including flags. The resident asset's path can
// name a fallback file shared by multiple failed texture loads.
pub(crate) unsafe fn key<R>(asset: Ptr, f: impl FnOnce(&[u8], u32) -> R) -> R {
    unsafe {
        let owner = asset.add(ASSET_OWNER).cast::<Ptr>().read();
        if !owner.is_null() {
            let id = asset.add(8).cast::<u32>().read();
            let at = asset_manager_get_asset(owner, id) as usize;
            if at < count(owner) {
                let row = entry(owner, at);
                let path =
                    std::slice::from_raw_parts((&raw const (*row).path).cast::<u8>(), PATH_SIZE);
                let n = path.iter().position(|&c| c == 0).unwrap_or(PATH_SIZE);
                return f(&path[..n], (*row).flags);
            }
        }
        // Standalone SDK objects have no owner. They carry their own path.
        let path = view::characters(asset.add(16));
        if path.is_empty() {
            f(&[], 0)
        } else {
            f(
                std::slice::from_raw_parts(path.first, path.len() as usize),
                0,
            )
        }
    }
}

pub(crate) unsafe fn compare(a: Ptr, b: Ptr) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    if a.is_null() || b.is_null() {
        return a.is_null().cmp(&b.is_null()).reverse();
    }
    unsafe {
        key(a, |path, flags| {
            key(b, |other, options| (path, flags).cmp(&(other, options)))
        })
    }
}

// Find by the immutable instance ID. The array is compacted on deletion,
// so no caller should cache a slot number over asset code.
pub(super) unsafe fn locate(owner: Ptr, id: u32, from: usize) -> Option<usize> {
    unsafe { (from..count(owner)).find(|&at| (*entry(owner, at)).id == id) }
}

// All paths are stored in a fixed field with a terminating zero. Never
// accept prefix matches or truncate an asset into another cache entry.
pub(super) unsafe fn lookup(owner: Ptr, kind: u32, flags: u32, key: &[u8]) -> Option<usize> {
    if key.len() >= PATH_SIZE {
        return None;
    }
    unsafe {
        (0..count(owner)).find(|&at| {
            let row = entry(owner, at);
            if (*row).kind != kind || (*row).flags != flags {
                return false;
            }
            let path = &(*row).path;
            path.starts_with(key) && path[key.len()] == 0
        })
    }
}

// Assignment and release are single-owner operations, only legal outside
// worker jobs. Refuse to wrap the 16-bit SDK count in either direction.
pub(super) unsafe fn adjust(owner: Ptr, id: u32, acquire: bool) {
    unsafe {
        let Some(at) = locate(owner, id, 0) else {
            eprintln!("Missing asset {id} during reference update");
            return;
        };
        let row = entry(owner, at);
        if acquire {
            (*row).attempts = 0;
            (*row).count = (*row)
                .count
                .checked_add(1)
                .expect("asset reference count overflow");
        } else if let Some(n) = (*row).count.checked_sub(1) {
            (*row).count = n;
        } else {
            eprintln!("Unbalanced release of asset {id}");
        }
    }
}

pub(super) unsafe fn hold(owner: Ptr, at: usize, mask: u32) {
    unsafe {
        let row = entry(owner, at);
        if (*row).hold == 0 && mask != 0 {
            *owner.add(ASSET_MANAGER_ASSET_HOLD_COUNT).cast::<i32>() += 1;
        }
        (*row).hold |= mask;
    }
}

pub(super) unsafe fn release(owner: Ptr, mask: u32) {
    unsafe {
        for i in 0..count(owner) {
            let row = entry(owner, i);
            if (*row).hold != 0 && (*row).hold & !mask == 0 {
                *owner.add(ASSET_MANAGER_ASSET_HOLD_COUNT).cast::<i32>() -= 1;
            }
            (*row).hold &= !mask;
        }
    }
}

pub(super) unsafe fn can_evict(row: *mut Entry, age: u32) -> bool {
    unsafe {
        if (*row).count != 0 || (*row).hold != 0 || (*row).state == 1 {
            return false;
        }
        if (*row).attempts >= age {
            return true;
        }
        (*row).attempts += 1;
        false
    }
}

pub(super) unsafe fn remove_slot(owner: Ptr, at: usize) {
    unsafe {
        let len = count(owner);
        assert!(at < len);
        let slot = entry(owner, at);
        // AssetInstanceCounter is trivially copyable. Preserve cache order,
        // including when adjacent entries were created by one nested load.
        std::ptr::copy(slot.add(1), slot, len - at - 1);
        owner
            .add(ASSET_MANAGER_ASSET_LIST_COUNT)
            .cast::<usize>()
            .write(len - 1);
    }
}

/// Iterate the live table in load order. A reload can load new dependencies
/// and relocate the table. Commit the timestamp before dispatch so a nested
/// reload sees the update. The clock callback only reads the file system.
pub(super) unsafe fn refresh(
    manager: Ptr,
    kind: u32,
    mut timestamp: impl FnMut(Ptr) -> Option<i64>,
    mut reload: impl FnMut(Ptr),
) {
    unsafe {
        let mut at = 0;
        while at < count(manager) {
            let row = entry(manager, at);
            at += 1;
            if (*row).kind != kind {
                continue;
            }
            if (*row).state == super::sync::FAILED {
                // A new request can retry after a mod or file reload.
                (*row).state = 0;
                continue;
            }
            let asset = (*row).asset;
            if !asset.is_null()
                && let Some(stamp) = timestamp(asset)
                && (*row).modified != stamp
            {
                (*row).modified = stamp;
                reload(asset);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null_mut;

    // Sorted by identity, deliberately unsorted by key or by address.
    fn fixture(test: impl FnOnce(Ptr, Ptr, Ptr, Ptr)) {
        let mut manager = [0_u64; 96];
        let owner = manager.as_mut_ptr().cast::<u8>();
        let mut slots = [[0_u64; 7]; 3];
        let mut ids = [null_mut(); 3];
        let mut rows: [Entry; 3] = std::array::from_fn(|i| {
            let asset = slots[i].as_mut_ptr().cast::<u8>();
            let id = (13 + i) as u32;
            let (kind, flags, name) = [
                (7, 2, b"Data/rope"),
                (7, 8, b"Data/rope"),
                (9, 2, b"Data/char"),
            ][i];
            ids[i] = asset;
            unsafe {
                asset.add(8).cast::<u32>().write(id);
                asset.add(ASSET_OWNER).cast::<Ptr>().write(owner);
            }
            let mut path = [0; PATH_SIZE];
            path[..name.len()].copy_from_slice(name);
            Entry {
                id,
                hold: 0,
                flags,
                count: 0,
                modified: 0,
                attempts: 0,
                kind,
                name: null_mut(),
                asset,
                state: 2,
                path,
                warning: false,
            }
        });
        unsafe {
            owner
                .add(ASSET_MANAGER_ASSET_LIST)
                .cast::<*mut Entry>()
                .write(rows.as_mut_ptr());
            owner
                .add(ASSET_MANAGER_ASSET_LIST_COUNT)
                .cast::<usize>()
                .write(rows.len());
        }
        test(owner, ids[0], ids[1], ids[2]);
    }

    #[test]
    fn refresh_follows_growth_and_marks_before_reentry() {
        fixture(|m, a, b, c| unsafe {
            let count_ptr = m.add(ASSET_MANAGER_ASSET_LIST_COUNT).cast::<usize>();
            count_ptr.write(1);
            let mut events = vec![];
            refresh(
                m,
                7,
                |_| Some(18),
                |asset| {
                    events.push(asset);
                    if asset == a {
                        refresh(m, 7, |_| Some(18), |_| panic!("reloaded twice"));
                        count_ptr.write(3);
                    }
                },
            );
            assert_eq!(events, vec![a, b]);
            refresh(m, 7, |_| Some(18), |_| panic!("no edit"));
            refresh(m, 7, |_| None, |_| panic!("invalid path"));
            refresh(m, 9, |_| Some(-1), |asset| events.push(asset));
            assert_eq!(events, vec![a, b, c]);
        });
    }

    #[test]
    fn order_and_identity_survive_slot_moves() {
        fixture(|m, a, b, c| unsafe {
            assert_eq!(lookup(m, 7, 8, b"Data/rope"), Some(1));
            assert_eq!(lookup(m, 7, 8, b"Data/rop"), None);
            assert_eq!(lookup(m, 9, 2, b"Data/rope"), None);
            assert_eq!(lookup(m, 7, 2, &[0; PATH_SIZE]), None);
            assert_eq!(compare(a, b), Ordering::Less);
            assert_eq!(compare(b, a), Ordering::Greater);
            assert_eq!(compare(c, b), Ordering::Less);
            assert_eq!(compare(null_mut(), b), Ordering::Less);
            assert_eq!(compare(c, c), Ordering::Equal);
            remove_slot(m, 0);
            assert_eq!(compare(c, b), Ordering::Less);
            assert_eq!(lookup(m, 7, 8, b"Data/rope"), Some(0));
            assert_eq!(locate(m, 13, 0), None);
            assert_eq!(locate(m, 15, 0), Some(1));
            remove_slot(m, 1);
            remove_slot(m, 0);
            assert_eq!(count(m), 0);
        });
    }

    #[test]
    fn held_reacquired_and_in_flight_entries_survive_collection() {
        fixture(|m, _, _, _| unsafe {
            let row = entry(m, 0);
            let total = m.add(ASSET_MANAGER_ASSET_HOLD_COUNT).cast::<i32>();
            hold(m, 0, 3);
            hold(m, 0, 4);
            hold(m, 1, 4);
            assert_eq!(total.read(), 2);
            release(m, 4);
            assert_eq!(total.read(), 1);
            assert_eq!((*row).hold, 3);
            assert!(!can_evict(row, 0));
            release(m, u32::MAX);
            assert_eq!(total.read(), 0);
            (*row).state = 1;
            assert!(!can_evict(row, 0));
            (*row).state = 2;
            assert!(!can_evict(row, 1));
            adjust(m, 13, true);
            assert!(!can_evict(row, 0));
            adjust(m, 13, false);
            assert!(!can_evict(row, 1));
            assert!(can_evict(row, 1));
        });
    }
}
