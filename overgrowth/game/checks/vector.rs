//! Standalone test driver. The table and storage operations are the ones
//! compiled into the game. The harness passes in actual C++ vector objects.
#![allow(dead_code, unused_imports, unused_macros)]

type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/iter.rs"]
mod iter;
#[path = "../src/view/tree.rs"]
mod tree;
unsafe fn cursor(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}
#[path = "../src/view/deque.rs"]
mod deque;
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/owners.rs"]
mod owners;
unsafe fn set_pointer(p: Ptr, v: Ptr) {
    unsafe {
        p.cast::<Ptr>().write(v);
    }
}
#[path = "../src/view/scan.rs"]
mod scan;
#[path = "../src/view/vector.rs"]
mod vector;

#[unsafe(no_mangle)]
unsafe extern "C" fn exercise(
    methods: &vector::Ops,
    op: u32,
    dst: Ptr,
    src: Ptr,
    val: Ptr,
    n: u64,
) {
    unsafe {
        match op {
            0 => methods.push(dst, val),
            1 => methods.push_move(dst, val),
            2 => methods.resize(dst, n),
            3 => methods.reserve(dst, n),
            4 => methods.resize_repeat(dst, n, val),
            5 => {
                methods.assign(dst, src);
            }
            6 => {
                methods.assign_move(dst, src);
            }
            7 => methods.assign_repeat(dst, n, val),
            8 => methods.pop(dst),
            9 => methods.clear(dst),
            10 | 11 => {
                let first = methods.at(dst, n);
                let mut out = NULL;
                let result = (&raw mut out).cast();
                if op == 10 {
                    methods.erase(result, dst, (&raw const first).cast_mut().cast());
                } else {
                    let mut last = val;
                    methods.erase_range(
                        result,
                        dst,
                        (&raw const first).cast_mut().cast(),
                        (&raw mut last).cast(),
                    );
                }
                assert_eq!(out, first);
            }
            12 => vector::swap(dst, src),
            13 => methods.emplace(dst),
            14 => {
                methods.free(dst);
                methods.init_copy(dst, src);
            }
            15 => {
                methods.free(dst);
                methods.init_n(dst, n);
            }
            16 => {
                methods.free(dst);
                methods.init_repeat(dst, n, val);
            }
            17 => {
                methods.free(dst);
                owners::vector(dst);
            }
            18 | 19 => {
                let owner = dst.cast::<owners::Vector>();
                let at = (*owner).begin.wrapping_add(n as usize * methods.stride);
                let mut result = NULL;
                let out = (&raw mut result).cast();
                let position = (&raw const at).cast_mut().cast();
                if op == 18 {
                    methods.insert(out, dst, position, val);
                } else {
                    let from = src.cast::<owners::Vector>();
                    methods.insert_iter(
                        out,
                        dst,
                        position,
                        (&raw mut (*from).begin).cast(),
                        (&raw mut (*from).end).cast(),
                    );
                }
                assert_eq!(
                    result,
                    (*owner).begin.wrapping_add(n as usize * methods.stride)
                );
            }
            20 | 21 => {
                let from = src.cast::<owners::Vector>();
                let first = (&raw mut (*from).begin).cast();
                let last = (&raw mut (*from).end).cast();
                if op == 20 {
                    methods.assign_iter(dst, first, last);
                } else {
                    methods.free(dst);
                    methods.init_iter(dst, first, last);
                }
            }
            _ => unreachable!(),
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn from_range(methods: &vector::Ops, op: u32, dst: Ptr, first: Ptr, last: Ptr) {
    unsafe {
        match op {
            0 => methods.init_frame_times(dst, first, last),
            1 => methods.init_scores(dst, first, last),
            2 => methods.assign_keys(dst, first, last),
            3 => methods.init_indices(dst, first, last),
            4 => methods.init_text_views(dst, first, last),
            5 => methods.init_list(dst, first),
            6 => {
                assert_eq!(dst, methods.assign_list(dst, first));
            }
            _ => unreachable!(),
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn exercise_bits(op: u32, owner: Ptr, n: u64, value: bool, src: Ptr) -> bool {
    use vector::bits as b;
    unsafe {
        match op {
            0 => {
                b::free(owner);
                b::init(owner, n, (&raw const value).cast_mut().cast());
            }
            1 => b::assign(owner, n, (&raw const value).cast_mut().cast()),
            2 => b::resize(owner, n),
            3 => b::clear(owner),
            4 => b::push(owner, value),
            5 => b::from_bytes(owner, src, src.wrapping_add(n as usize)),
            6 => {
                let mut slot = [0usize; 2];
                let out = slot.as_mut_ptr().cast();
                b::at(out, owner, n);
                assert_eq!(b::get(out), b::value(owner, n));
                assert_eq!(b::set(out, value), out);
                return b::get(out);
            }
            _ => unreachable!(),
        }
        assert_eq!(
            b::size(owner),
            match op {
                3 => 0,
                4 => n + 1,
                _ => n,
            }
        );
        true
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn compact(ops: &element::Ops, first: Ptr, last: Ptr, out: Ptr, mode: i32) {
    unsafe {
        ops.filter(out, first, last, |p| p.cast::<i32>().read() % 5 == mode);
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn search(out: Ptr, first: Ptr, last: Ptr, key: Ptr) {
    unsafe {
        scan::string(out, first, last, key);
    }
}
