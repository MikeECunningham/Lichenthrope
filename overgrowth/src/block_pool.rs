// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! First-fit bookkeeping for differential tests. The fixture owns the backup vector and
//! handles heap overflow. A nonzero block count denotes an occupied record.
use super::{Bitmap, Block};
use std::ffi::c_void;
use std::ptr::null_mut;

fn reservation(map: &Bitmap, size: usize, bytes: usize) -> Option<(usize, u16)> {
    if size == 0 {
        return None;
    }
    let count = u16::try_from(bytes.div_ceil(size)).ok()?;
    if count == 0 {
        return None;
    }
    let begin = map.first(usize::from(count));
    (begin >= 0).then_some((begin as usize, count))
}

#[unsafe(no_mangle)]
extern "C" fn lich_block_room(map: &Bitmap, size: usize, bytes: usize) -> bool {
    reservation(map, size, bytes).is_some()
}

// SAFETY: BlockAllocator::Init maintains one initialized allocation record
// per bit, with a separately owned backing pool of size * map.size bytes.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_block_take(
    map: &mut Bitmap,
    records: *mut Block,
    pool: *mut u8,
    size: usize,
    bytes: usize,
) -> *mut c_void {
    let Some((index, count)) = reservation(map, size, bytes) else {
        return null_mut();
    };
    let records = unsafe { std::slice::from_raw_parts_mut(records, map.size) };
    let Some(record) = records.iter_mut().find(|r| r.count == 0) else {
        return null_mut();
    };
    let Some(offset) = index.checked_mul(size) else {
        return null_mut();
    };
    let address = pool.wrapping_add(offset).cast();
    map.assign(index, count as usize, true);
    *record = Block {
        index,
        count,
        address,
    };
    address
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_block_release(
    map: &mut Bitmap,
    records: *mut Block,
    ptr: *mut c_void,
) -> bool {
    if map.size == 0 || ptr.is_null() {
        return false;
    }
    let records = unsafe { std::slice::from_raw_parts_mut(records, map.size) };
    if let Some(record) = records.iter_mut().find(|r| r.address == ptr) {
        map.assign(record.index, record.count as usize, false);
        *record = Block {
            index: 0,
            count: 0,
            address: null_mut(),
        };
        true
    } else {
        false
    }
}
