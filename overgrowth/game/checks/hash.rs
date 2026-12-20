//! Use the actual SDK buckets and compare both hashes and iterator addresses.
#![allow(dead_code, unused_imports)]
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/hash.rs"]
mod hash;
#[path = "../src/view/iter.rs"]
mod iter;
#[path = "../src/view/owners.rs"]
mod owners;
#[path = "../src/view/tree.rs"]
mod tree;
unsafe fn cursor(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}

fn key(n: u32) -> hash::Key {
    use hash::Key::*;
    [Signed, Unsigned, Byte, Word, Text, Pipeline][n as usize]
}
#[unsafe(no_mangle)]
unsafe extern "C" fn probe(table: Ptr, k: Ptr, tag: u32, size: u64, code: u64) -> Ptr {
    unsafe {
        assert_eq!(hash::size(table), size);
        assert_eq!(hash::empty(table), size == 0);
        let kind = key(tag);
        assert_eq!(kind.code(k), code as usize);
        kind.lookup(table, k)
    }
}

use hash::mutation::Ops;
#[unsafe(no_mangle)]
unsafe extern "C" fn access(ops: &Ops, table: Ptr, k: Ptr, tag: u32) -> Ptr {
    unsafe { ops.access(key(tag), table, k) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn erase(ops: &Ops, table: Ptr, k: Ptr, tag: u32) -> u64 {
    unsafe { ops.erase(key(tag), table, k) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn erase_at(ops: &Ops, table: Ptr, it: Ptr, tag: u32) -> Ptr {
    let mut result = NULL;
    unsafe { ops.erase_at(key(tag), (&raw mut result).cast(), table, it) }
    result
}
#[unsafe(no_mangle)]
unsafe extern "C" fn clear_table(ops: &Ops, table: Ptr) {
    unsafe { ops.clear(table) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn add(ops: &Ops, table: Ptr, k: Ptr, tag: u32, dst: Ptr) {
    unsafe { ops.add(key(tag), dst, table, k) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn allocate_table() -> Ptr {
    unsafe { hash::mutation::create() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn swap_table(a: Ptr, b: Ptr) {
    unsafe { hash::mutation::swap(a, b) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn assign_table(ops: &Ops, dst: Ptr, src: Ptr) -> Ptr {
    unsafe { ops.assign(hash::Key::Signed, dst, src) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn copy_range(ops: &Ops, table: Ptr, start: Ptr, end: Ptr) {
    unsafe { ops.range(table, start, end) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn emplace_value(ops: &Ops, table: Ptr, k: Ptr, v: Ptr, dst: Ptr) {
    unsafe { ops.emplace(hash::Key::Signed, dst, table, k, v) }
}
