//! Use the actual SDK buckets and compare both hashes and iterator addresses.
#![allow(dead_code, unused_imports)]
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/element.rs"]
mod element;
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

#[path = "../src/view/flat.rs"]
mod flat;
#[path = "../src/text/buffer.rs"]
mod text;

use flat::Kind;
fn kind(i: u32) -> Kind {
    use Kind::*;
    [Bone, Label, Patch, Timed, Number, Samples, Mod][i as usize]
}

#[unsafe(no_mangle)]
unsafe extern "C" fn query(map: Ptr, i: u32, key: Ptr) -> Ptr {
    let mut result = NULL;
    unsafe {
        kind(i).find((&raw mut result).cast(), map, key);
        if i == 0 {
            let mut end = NULL;
            flat::end::<48>((&raw mut end).cast(), map);
            let pair = flat::bone_pair(map, tree::lookup::bytes(key));
            assert_eq!(pair, (result != end).then(|| result.add(8)));
        }
    }
    result
}

unsafe fn walk<const STRIDE: usize, const ALIGN: usize>(map: Ptr, values: Ptr, n: usize) {
    unsafe {
        let mut it = NULL;
        let mut limit = NULL;
        let position = (&raw mut it).cast();
        flat::begin::<STRIDE>(position, map);
        flat::end::<STRIDE>((&raw mut limit).cast(), map);
        for i in 0..n {
            assert_ne!(it, limit);
            assert_eq!(
                flat::get::<ALIGN>(position),
                values.cast::<Ptr>().add(i).read()
            );
            if i % 2 == 0 {
                let mut returned = NULL;
                let old = it;
                flat::post::<STRIDE>((&raw mut returned).cast(), position, 0);
                assert_eq!(returned, old);
            } else {
                assert_eq!(flat::next::<STRIDE>(position), position);
            }
        }
        assert_eq!(it, limit);
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn compare(map: Ptr, i: u32, values: Ptr, n: usize, clear: bool) {
    use Kind::*;
    unsafe {
        match kind(i) {
            Bone | Label => walk::<48, 8>(map, values, n),
            Patch => walk::<288, 8>(map, values, n),
            Timed => walk::<20, 4>(map, values, n),
            Number => walk::<12, 4>(map, values, n),
            Samples => walk::<40, 8>(map, values, n),
            Mod => walk::<24, 8>(map, values, n),
        }
        if clear {
            kind(i).clear(map)
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn value(map: Ptr, i: u32, key: Ptr, take: bool) -> Ptr {
    unsafe { kind(i).index(map, key, take) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn update(out: Ptr, map: Ptr, key: Ptr, action: u32) {
    use flat::mutation::*;
    unsafe {
        match action {
            0 => insert_time(out, map, key),
            1 => erase_time(out, map, key),
            2 => insert_module(out, map, NULL, key),
            _ => unreachable!(),
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn clone_bones(dst: Ptr, src: Ptr) {
    unsafe { assert_eq!(flat::mutation::assign_bones(dst, src), dst) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn reset_rig(table: Ptr) {
    unsafe { flat::mutation::reset_bones(table) }
}

unsafe extern "C" {
    #[link_name = "lich_empty_bone_table"]
    fn empty_bone_table() -> Ptr;
}
