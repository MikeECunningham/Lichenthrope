//! Exercise the linked client operations on C++-allocated trees.
#![allow(dead_code, unused_imports)]
type Ptr = *mut u8;
#[path = "../src/view/iter.rs"]
mod iter;
#[path = "../src/view/tree.rs"]
mod tree;
unsafe fn cursor(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn find(tree: Ptr, key: Ptr, kind: u32) -> Ptr {
    use tree::lookup::*;
    let function = match kind {
        0 => find_signed,
        1 => find_unsigned,
        2 => find_byte,
        3 => find_word,
        4 => find_text,
        5 => find_literal,
        6 => find_int_pair,
        7 => find_number_text,
        8 => find_text_number,
        9 => find_text_pair,
        10 => find_channel,
        11 => find_position,
        _ => unreachable!(),
    };
    let mut result: Ptr = std::ptr::null_mut();
    unsafe { function((&raw mut result).cast(), tree, key) };
    result
}
#[unsafe(no_mangle)]
unsafe extern "C" fn count(tree: Ptr, key: Ptr, kind: u32) -> u64 {
    use tree::lookup::*;
    let function = match kind {
        0 => count_signed,
        1 => count_unsigned,
        2 => count_byte,
        4 => count_text,
        6 => count_int_pair,
        7 => count_number_text,
        12 => {
            let path = unsafe { std::ffi::CStr::from_ptr(key.cast::<Ptr>().read().cast()) };
            return u64::from(unsafe { Key::literal_pair(tree, path) }.is_some());
        }
        _ => unreachable!(),
    };
    unsafe { function(tree, key) }
}

use tree::lookup::Key;

#[unsafe(no_mangle)]
unsafe extern "C" fn stride(map: Ptr, output: *mut f32) -> bool {
    unsafe {
        let Some(pair) = Key::literal_pair(map, c"ground_speed") else {
            return false;
        };
        output.write(pair.add(32).cast::<f32>().read());
        true
    }
}
use tree::mutation::Ops;
#[unsafe(no_mangle)]
unsafe extern "C" fn probe_access(ops: &Ops, tree: Ptr, key: Ptr) -> Ptr {
    unsafe { ops.access(Key::Signed, tree, key) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn remove_one(ops: &Ops, tree: Ptr, key: Ptr) -> u64 {
    unsafe { ops.remove(Key::Signed, tree, key) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn erase(ops: &Ops, tree: Ptr, mut first: Ptr, mut last: Ptr) -> Ptr {
    let mut out: Ptr = std::ptr::null_mut();
    unsafe {
        if last.is_null() {
            ops.erase((&raw mut out).cast(), tree, (&raw mut first).cast());
        } else {
            ops.erase_range(
                (&raw mut out).cast(),
                tree,
                (&raw mut first).cast(),
                (&raw mut last).cast(),
            );
        }
    }
    out
}
#[unsafe(no_mangle)]
unsafe extern "C" fn clear(ops: &Ops, tree: Ptr) {
    unsafe { ops.clear(tree) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn swap_trees(a: Ptr, b: Ptr) {
    unsafe { tree::balance::swap(a, b) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn place(ops: &Ops, tree: Ptr, key: Ptr, value: Ptr, eager: bool) -> bool {
    let mut result = [0_u64; 2];
    unsafe {
        ops.insert(
            Key::Signed,
            result.as_mut_ptr().cast(),
            tree,
            key,
            value,
            eager,
        );
    }
    result[1] != 0
}
#[unsafe(no_mangle)]
unsafe extern "C" fn upper(tree: Ptr, key: Ptr) -> Ptr {
    let mut out: Ptr = std::ptr::null_mut();
    unsafe {
        Key::Signed.upper((&raw mut out).cast(), tree, key);
    }
    out
}

#[unsafe(no_mangle)]
unsafe extern "C" fn copy_tree(ops: &Ops, tree: Ptr, source: Ptr, mode: u32) {
    unsafe {
        match mode {
            0 => ops.copy_init(tree, source),
            1 => assert_eq!(ops.copy_assign(tree, source), tree),
            2 => tree::mutation::move_init(tree, source),
            3 => assert_eq!(ops.move_assign(tree, source), tree),
            4 => ops.list(tree, source, Key::Signed, 4),
            5 => ops.list(tree, source, Key::Text, 40),
            _ => unreachable!(),
        }
    }
}
