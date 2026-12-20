// Altered Rust translation of Bullet btHashedSimplePairCache.
// Copyright Erwin Coumans and contributors, see ../BULLET-LICENSE.txt.
use super::super::bullet_array::Array;
use super::*;
use std::{mem::MaybeUninit, ptr};
#[repr(C)]
pub(in super::super) struct Cache {
    vtable: *const (),
    pub(in super::super) pairs: Array<ChildPair>,
    heads: Array<i32>,
    next: Array<i32>,
}
bt_table!("23btHashedSimplePairCache"; destroy,dispose,remove,add,items);
impl Cache {
    fn table(&self) -> Table<ChildPair> {
        Table {
            pairs: self.pairs.data,
            heads: self.heads.data,
            next: self.next.data,
            count: self.pairs.len,
            slots: self.heads.len,
            mask: (self.pairs.cap as u32).wrapping_sub(1),
        }
    }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCacheC1Ev")]
pub(in super::super) unsafe extern "C" fn create(out: *mut Cache) {
    unsafe {
        out.write(Cache {
            vtable: VIRTUALS,
            pairs: Array::default(),
            heads: Array::default(),
            next: Array::default(),
        });
        (*out).pairs.reserve(2);
        grow(&mut *out);
    }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCacheC2Ev")]
unsafe extern "C" fn create_base(out: *mut Cache) {
    unsafe { create(out) }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCacheD1Ev")]
pub(in super::super) unsafe extern "C" fn destroy(c: &mut Cache) {
    unsafe {
        c.next.clear();
        c.heads.clear();
        c.pairs.clear()
    }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCacheD2Ev")]
unsafe extern "C" fn destroy_base(c: &mut Cache) {
    unsafe { destroy(c) }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCacheD0Ev")]
unsafe extern "C" fn dispose(c: *mut Cache) {
    unsafe {
        destroy(&mut *c);
        bt_abi::delete(c.cast(), size_of::<Cache>())
    }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCache14removeAllPairsEv")]
pub(in super::super) unsafe extern "C" fn clear(c: &mut Cache) {
    unsafe {
        destroy(c);
        c.pairs.reserve(2);
        grow(c)
    }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCache10growTablesEv")]
unsafe extern "C" fn grow(c: &mut Cache) {
    let (old, next) = (c.heads.len, c.pairs.cap);
    if next <= old {
        return;
    }
    unsafe {
        c.heads.resize_raw(next);
        c.next.resize_raw(next);
    }
    let mut table = c.table();
    table.count = old;
    lich_child_grow(&mut table);
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCache8findPairEii")]
pub(in super::super) unsafe extern "C" fn find(c: &Cache, a: i32, b: i32) -> *mut ChildPair {
    let table = c.table();
    let idx = lich_child_find(&table, a, b);
    if idx < 0 {
        ptr::null_mut()
    } else {
        unsafe { table.pairs.add(idx as usize) }
    }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCache15internalAddPairEii")]
pub(in super::super) unsafe extern "C" fn add(c: &mut Cache, a: i32, b: i32) -> *mut ChildPair {
    unsafe {
        let existing = find(c, a, b);
        if !existing.is_null() {
            return existing;
        }
        c.pairs.push(ChildPair {
            a,
            b,
            data: MaybeUninit::new(ptr::null_mut()),
        });
        grow(c);
        let mut table = c.table();
        lich_child_insert(&mut table, a, b);
        table.pairs.add(table.count as usize - 1)
    }
}
#[unsafe(export_name = "_ZN23btHashedSimplePairCache21removeOverlappingPairEii")]
pub(in super::super) unsafe extern "C" fn remove(c: &mut Cache, a: i32, b: i32) -> *mut c_void {
    let mut table = c.table();
    let idx = lich_child_find(&table, a, b);
    if idx < 0 {
        return ptr::null_mut();
    }
    let data = unsafe { (*table.pairs.add(idx as usize)).data.assume_init() };
    lich_child_remove(&mut table, a, b, idx);
    c.pairs.len -= 1;
    data
}
extern "C" fn items(c: &mut Cache) -> *mut ChildPair {
    c.pairs.data
}
