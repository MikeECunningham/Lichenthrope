//! Utility/block_allocator from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: block_allocator.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

use crate::{
    NULL, Ptr, Storage,
    view::{
        allocations::{delete_array, new_array},
        sync,
    },
};
use std::{ffi::CStr, io::Write};

#[repr(C)]
struct Allocation {
    line: u32,
    file: Ptr,
    length: u32,
    watched: bool,
    taken: bool,
}

// A caller may own the backing memory. Only the three pointed-to
// allocations are released here. All reservations hold the same mutex
// as the templated deallocator used by SDK consumers.
#[repr(C)]
struct Blocks {
    bytes: u32,
    stride: u16,
    count: u32,
    live: u32,
    entries: *mut Allocation,
    bitmap: Ptr,
    lock: [u64; 5],
    pool: Ptr,
}
const _: () = {
    assert!(size_of::<Blocks>() == 80 && size_of::<Allocation>() == 24);
    assert!(std::mem::offset_of!(Blocks, lock) == 32);
    assert!(std::mem::offset_of!(Blocks, pool) == 72);
    assert!(std::mem::offset_of!(Allocation, taken) == 21);
};

unsafe extern "C" fn init(p: Ptr, bytes: u32, stride: u16) {
    unsafe {
        let count = bytes.checked_div(stride as u32).unwrap_or(0);
        let pool = new_array::<1>(bytes.into());
        let entries = new_array::<24>(count.into()).cast::<Allocation>();
        let bitmap = new_array::<1>(count.into());
        // An untouched block must never depend on a previous heap user.
        entries.write_bytes(0, count as usize);
        bitmap.write_bytes(0, count as usize);
        p.cast::<Blocks>().write(Blocks {
            bytes,
            stride,
            count,
            live: 0,
            entries,
            bitmap,
            lock: [0; 5],
            pool,
        });
    }
}
unsafe extern "C" fn destroy(p: Ptr) {
    let b = unsafe { &*p.cast::<Blocks>() };
    unsafe {
        delete_array(b.bitmap);
        delete_array(b.entries.cast());
        delete_array(b.pool);
    }
}
unsafe extern "C" fn count(p: Ptr) -> u32 {
    unsafe { (*p.cast::<Blocks>()).count }
}

fn reserve(bitmap: &mut [u8], count: usize) -> Option<usize> {
    if count == 0 || count > bitmap.len() {
        return None;
    }
    let mut start = 0;
    for i in 0..bitmap.len() {
        if bitmap[i] != 0 {
            start = i + 1;
        } else if i + 1 - start == count {
            if start > i32::MAX as usize {
                return None;
            }
            bitmap[start..=i].fill(1);
            return Some(start);
        }
    }
    None
}

unsafe extern "C" fn first_free(p: Ptr, needed: u32) -> i32 {
    unsafe {
        let b = p.cast::<Blocks>();
        let bits = std::slice::from_raw_parts_mut((*b).bitmap, (*b).count as usize);
        reserve(bits, needed as usize).map_or(-1, |id| id as i32)
    }
}

unsafe fn file_name<'a>(file: Ptr) -> &'a [u8] {
    if file.is_null() {
        return b"(unknown)";
    }
    unsafe { CStr::from_ptr(file.cast()).to_bytes() }
}

unsafe extern "C" fn allocate(p: Ptr, size: u32, line: u32, file: Ptr, watched: bool) -> Ptr {
    unsafe {
        let b = p.cast::<Blocks>();
        let guard = std::pin::pin!(Storage::<8>::new(Some(sync::drop_lock_guard)));
        guard.create(|ptr| sync::init_lock_guard(ptr, (&raw mut (*b).lock).cast()));
        let stride = (*b).stride as u32;
        if stride == 0 || size == 0 {
            return NULL;
        }
        // Do not narrow to 16 bits before checking capacity. Large requests
        // must never wrap around to a smaller successful allocation.
        let needed = size.div_ceil(stride);
        let pos = first_free(p, needed);
        if pos < 0 {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "Block allocator exhausted. Active allocations");
            for i in 0..(*b).count as usize {
                let slot = &*(*b).entries.add(i);
                if slot.taken {
                    let _ = out.write_all(file_name(slot.file));
                    let _ = writeln!(out, "\t: {} size: {}", slot.line, slot.length);
                }
            }
            return NULL;
        }
        (*b).entries.add(pos as usize).write(Allocation {
            line,
            file,
            length: needed * stride,
            watched,
            taken: true,
        });
        (*b).live += 1;
        if watched {
            let mut out = std::io::stdout().lock();
            let _ = write!(out, "Allocated {} bytes - ", size);
            let _ = out.write_all(file_name(file));
            let _ = writeln!(out, " on line {}", line);
        }
        (*b).pool.add(pos as usize * stride as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reservations_are_contiguous_and_failure_does_not_mutate_occupancy() {
        let mut bits = [0, 1, 0, 0, 0, 1, 0];
        let saved = bits;
        assert_eq!(reserve(&mut bits, 4), None);
        assert_eq!(reserve(&mut bits, 65537), None);
        assert_eq!(reserve(&mut bits, 0), None);
        assert_eq!(bits, saved);
        assert_eq!(reserve(&mut bits, 2), Some(2));
        assert_eq!(reserve(&mut bits, 1), Some(0));
        assert_eq!(bits, [1, 1, 1, 1, 0, 1, 0]);
    }
    #[test]
    fn identical_first_fit_after_reusing_a_dirty_pool() {
        for _ in 0..32 {
            let mut obj = [u64::MAX; 10];
            let p = obj.as_mut_ptr().cast::<u8>();
            unsafe {
                init(p, 67, 8);
                let base = (*p.cast::<Blocks>()).pool;
                assert_eq!(count(p), 8);
                for (size, start) in [(1, 0), (9, 8), (40, 24)] {
                    assert_eq!(allocate(p, size, 1, NULL, false), base.add(start));
                }
                assert_eq!((*p.cast::<Blocks>()).live, 3);
                destroy(p);
            }
        }
    }
}
