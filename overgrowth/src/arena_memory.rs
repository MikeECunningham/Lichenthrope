// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Release allocator bookkeeping from Source/Memory. The non-owning stack
//! receives its buffer from Allocation. The bitmap owns only its own words
//! and uses the original engine allocation hooks to keep accounting intact.
//!
//! Safety of the C++ entry points: constructors receive writable, aligned
//! storage. Subsequent calls borrow the initialized object for the duration
//! of the call. The corresponding owner serializes mutation. Stack payloads
//! and block payloads are never interpreted or borrowed here.

#[cfg(not(lich_client))]
#[path = "block_pool.rs"]
mod block_pool;
#[cfg(not(lich_client))]
use std::ffi::c_void;

#[cfg(not(lich_client))]
#[repr(C)]
struct Block {
    index: usize,
    count: u16,
    address: *mut c_void,
}
#[cfg(not(lich_client))]
use std::ptr::write;
use std::ptr::null_mut;

#[cfg(not(lich_client))]
unsafe extern "C" {
    #[link_name = "_Z10FatalErrorPKcS0_z"]
    fn fatal_error(title: *const std::ffi::c_char, message: *const std::ffi::c_char, ...) -> !;
    #[link_name = "_Z9og_mallocmh"]
    fn og_malloc(len: usize, source: u8) -> *mut c_void;
    #[link_name = "_Z7og_freePv"]
    fn og_free(mem: *mut c_void);
}

#[repr(C)]
struct Bitmap {
    size: usize,
    words: *mut u64,
}

impl Bitmap {
    #[cfg(not(lich_client))]
    fn make(size: usize) -> Self {
        let count = size.div_ceil(64);
        let words = if count == 0 {
            null_mut()
        } else {
            let bytes = count * size_of::<u64>();
            let ptr = unsafe { og_malloc(bytes, 0) }.cast::<u64>();
            if ptr.is_null() {
                std::alloc::handle_alloc_error(std::alloc::Layout::new::<u64>());
            }
            // Also initialize the unused bits at the end. The source's
            // read-modify-write of the first bit reads uninitialized memory.
            unsafe { ptr.write_bytes(0, count) };
            ptr
        };
        Self { size, words }
    }

    #[cfg(not(lich_client))]
    fn release(&mut self) {
        if !self.words.is_null() {
            unsafe { og_free(self.words.cast()) };
        }
        self.words = null_mut();
        self.size = 0;
    }

    fn get(&self, i: usize) -> bool {
        i < self.size && unsafe { *self.words.add(i / 64) } & (1 << (i % 64)) != 0
    }

    fn assign(&mut self, index: usize, count: usize, on: bool) {
        let end = index.saturating_add(count).min(self.size);
        for i in index..end {
            let word = unsafe { &mut *self.words.add(i / 64) };
            let mask = 1 << (i % 64);
            if on {
                *word |= mask;
            } else {
                *word &= !mask;
            }
        }
    }
    fn first(&self, needed: usize) -> i32 {
        let mut left = needed;
        for i in 0..self.size {
            if self.get(i) {
                left = needed;
            } else {
                left = left.wrapping_sub(1);
            }
            if left == 0 {
                return (i + 1 - needed) as i32;
            }
        }
        -1
    }
}

// Only the standalone oracle links the allocator constructors and bitmap ABI.
#[cfg(not(lich_client))]
mod fixture {
    use super::*;
    #[unsafe(export_name = "_ZN8BitarrayC1Em")]
    unsafe extern "C" fn bitmap_new(this: *mut Bitmap, size: usize) {
        unsafe { write(this, Bitmap::make(size)) };
    }
    #[unsafe(export_name = "_ZN8BitarrayC2Em")]
    unsafe extern "C" fn bitmap_sub(this: *mut Bitmap, size: usize) {
        unsafe { bitmap_new(this, size) }
    }
    #[unsafe(export_name = "_ZN8BitarrayD1Ev")]
    extern "C" fn bitmap_delete(this: &mut Bitmap) {
        this.release();
    }
    #[unsafe(export_name = "_ZN8BitarrayD2Ev")]
    extern "C" fn bitmap_delete_sub(this: &mut Bitmap) {
        this.release();
    }
    #[unsafe(export_name = "_ZN8Bitarray14ResizeAndResetEm")]
    extern "C" fn bitmap_reset(this: &mut Bitmap, size: usize) {
        this.release();
        *this = Bitmap::make(size);
    }
    #[unsafe(export_name = "_ZN8Bitarray16GetFirstFreeSlotEm")]
    extern "C" fn bitmap_first(this: &Bitmap, needed: usize) -> i32 {
        this.first(needed)
    }
    #[unsafe(export_name = "_ZN8Bitarray6GetBitEm")]
    // The C++ caller consumes the entire low byte. Require a zero-extended
    // value even when LLVM implements a bit test with a variable shift.
    extern "C" fn bitmap_get(this: &Bitmap, i: usize) -> u8 {
        u8::from(this.get(i))
    }
    #[unsafe(export_name = "_ZN8Bitarray6SetBitEm")]
    extern "C" fn bitmap_set(this: &mut Bitmap, i: usize) {
        this.assign(i, 1, true);
    }
    #[unsafe(export_name = "_ZN8Bitarray7FreeBitEm")]
    extern "C" fn bitmap_free(this: &mut Bitmap, i: usize) {
        this.assign(i, 1, false);
    }
    #[unsafe(export_name = "_ZN8Bitarray7SetBitsEmm")]
    extern "C" fn bitmap_fill(this: &mut Bitmap, i: usize, count: usize) {
        this.assign(i, count, true);
    }
    #[unsafe(export_name = "_ZN8Bitarray8FreeBitsEmm")]
    extern "C" fn bitmap_clear(this: &mut Bitmap, i: usize, count: usize) {
        this.assign(i, count, false);
    }

    #[unsafe(export_name = "_ZN15BlockAllocationC1EmmPv")]
    unsafe extern "C" fn block_new(this: *mut Block, index: usize, count: usize, address: *mut c_void) {
        unsafe {
            write(
                this,
                Block {
                    index,
                    count: count as u16,
                    address,
                },
            )
        }
    }
    #[unsafe(export_name = "_ZN15BlockAllocationC2EmmPv")]
    unsafe extern "C" fn block_sub(this: *mut Block, index: usize, count: usize, address: *mut c_void) {
        unsafe { block_new(this, index, count, address) }
    }
    #[unsafe(export_name = "_ZN15BlockAllocationC1Ev")]
    unsafe extern "C" fn block_empty(this: *mut Block) {
        unsafe { block_new(this, 0, 0, null_mut()) }
    }
    #[unsafe(export_name = "_ZN15BlockAllocationC2Ev")]
    unsafe extern "C" fn block_empty_sub(this: *mut Block) {
        unsafe { block_empty(this) }
    }
    #[unsafe(export_name = "_ZN15BlockAllocation7IsValidEv")]
    extern "C" fn valid(this: &Block) -> bool {
        this.count != 0
    }
}

#[repr(C)]
struct Stack {
    mem: *mut u8,
    frame: u32,
    current: u32,
    slots: [usize; 100],
    top: i32,
    size: usize,
}
impl Stack {
    fn init(mem: *mut u8, size: usize) -> Self {
        Self {
            mem,
            size,
            frame: 0,
            current: 0,
            slots: [0; 100],
            top: 0,
        }
    }
}
#[cfg(not(lich_client))]
#[unsafe(export_name = "_ZN14StackAllocator4InitEPvm")]
unsafe extern "C" fn stack_init(this: *mut Stack, mem: *mut u8, size: usize) {
    unsafe { write(this, Stack::init(mem, size)) }
}
#[cfg(not(lich_client))]
#[unsafe(export_name = "_ZN14StackAllocator7DisposeEv")]
extern "C" fn dispose(this: &mut Stack) {
    *this = Stack::init(null_mut(), 0);
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN14StackAllocator5AllocEm"))]
extern "C" fn alloc(this: &mut Stack, requested: usize) -> *mut u8 {
    this.frame = this.frame.wrapping_add(1);
    this.current = this.current.wrapping_add(1);
    let top = this.top as usize;
    let begin = this.slots[top];
    // Upstream reserves two stack entries and does not allow an exact fit.
    if let Some(end) = begin.checked_add(requested)
        && end < this.size
        && top < 98
    {
        this.top += 1;
        this.slots[top + 1] = end;
        return this.mem.wrapping_add(begin);
    }
    eprintln!("Stack allocation failed for {requested} bytes at depth {top}");
    null_mut()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN14StackAllocator4FreeEPv"))]
extern "C" fn free_block(this: &mut Stack, ptr: *mut u8) {
    if this.top == 0 {
        #[cfg(lich_client)]
        panic!("memory stack underflow");
        #[cfg(not(lich_client))]
        unsafe {
            fatal_error(
                c"Memory stack underflow".as_ptr(),
                c"Calling Free() on StackMemoryBlock with no stack elements".as_ptr(),
            )
        }
    }
    this.current = this.current.wrapping_sub(1);
    this.top -= 1;
    if ptr != this.mem.wrapping_add(used(this)) {
        eprintln!("Freed a block outside the top of the memory stack");
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN14StackAllocator12TopBlockSizeEv"))]
extern "C" fn top_size(this: &Stack) -> usize {
    if this.top == 0 {
        0
    } else {
        used(this) - this.slots[this.top as usize - 1]
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN14StackAllocator21AllocatedAmountMemoryEv"))]
extern "C" fn used(this: &Stack) -> usize {
    this.slots[this.top as usize]
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN14StackAllocator21GetCurrentAllocationsEv"))]
extern "C" fn current(this: &Stack) -> u32 {
    this.current
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN14StackAllocator26GetAndResetAllocationCountEv"))]
extern "C" fn reset_count(this: &mut Stack) -> u32 {
    std::mem::take(&mut this.frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_word_first_fit() {
        let mut words = [0u64; 3];
        let mut b = Bitmap {
            size: 135,
            words: words.as_mut_ptr(),
        };
        b.assign(0, 61, true);
        b.assign(129, 6, true);
        assert_eq!(b.first(69), -1);
        assert_eq!(b.first(68), 61);
        b.assign(61, 68, true);
        b.assign(63, 70, false);
        assert_eq!(b.first(70), 63);
        assert!(b.get(133));
    }
    #[test]
    fn top_and_count_follow_lifo() {
        let mut space = [0; 64];
        let mut s = Stack::init(space.as_mut_ptr(), 64);
        let p = alloc(&mut s, 7);
        let q = alloc(&mut s, 12);
        assert_eq!(q, p.wrapping_add(7));
        assert_eq!(used(&s), 19);
        assert_eq!(top_size(&s), 12);
        free_block(&mut s, q);
        assert_eq!(top_size(&s), 7);
        assert_eq!(reset_count(&mut s), 2);
        assert_eq!(reset_count(&mut s), 0);
        free_block(&mut s, p);
        assert_eq!(current(&s), 0);
        assert_eq!(used(&s), 0);
    }
}
