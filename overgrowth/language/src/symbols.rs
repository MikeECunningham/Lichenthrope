//! Name and overload indices. Altered implementation of AngelScript 2.32
//! as_symboltable.h, copyright Andreas Jonsson. See LICENSE.
//!
//! A declaration has two positions. The unordered entry vector determines
//! the exported numeric index. Each name also owns an ordered list of the
//! indices of its overloads. Removing a declaration fills the gap with the
//! last entry and repairs its index *in place* in the overload list.
//!
//! # Safety
//! Table storage and entries belong to a live builder, module or engine.
//! Name and namespace offsets are checked in abi/builder.cpp. Iterators
//! borrow their table. A filter must not mutate it during a search.
use super::{
    NULL, Ptr,
    array::{self, Array},
    map::{Indexes, Map, Qualified},
};
use std::{
    mem::{MaybeUninit, offset_of},
    ptr,
};

use super::as_datatype;

type Names = Map<Qualified, Indexes>;
type Entries = Array<Ptr>;
type List = Array<u32>;

#[repr(C)]
struct Table {
    names: Names,
    entries: [usize; 4],
    size: u32,
}

#[repr(C)]
struct Iter {
    table: Ptr,
    index: u32,
}
const _: () = assert!(size_of::<Table>() == 152 && size_of::<Iter>() == 16);

#[inline]
unsafe fn entries(table: Ptr) -> Ptr {
    unsafe { table.add(offset_of!(Table, entries)) }
}
#[inline]
unsafe fn count(table: Ptr) -> *mut u32 {
    unsafe { table.add(offset_of!(Table, size)).cast() }
}

pub(super) unsafe fn init(table: Ptr) {
    unsafe {
        Names::init(table);
        array::init(entries(table));
        count(table).write(0);
    }
}
pub(super) unsafe extern "C" fn dispose(table: Ptr) {
    unsafe {
        Entries::destroy(entries(table));
        Names::dispose(table);
    }
}
pub(super) unsafe fn clear(table: Ptr) {
    unsafe {
        Entries::set_length(entries(table), 0);
        Names::clear(table);
        count(table).write(0);
    }
}
pub(super) unsafe fn allocate(table: Ptr, n: u32, keep: bool) {
    unsafe {
        Entries::allocate(entries(table), n, keep);
        if !keep {
            Names::clear(table);
        }
    }
}
pub(super) unsafe fn swap(table: Ptr, other: Ptr) {
    if table == other {
        return;
    }
    unsafe {
        Names::swap_with(table, other);
        array::swap_with(entries(table), entries(other));
        ptr::swap(count(table), count(other));
    }
}

pub(super) unsafe fn size(table: Ptr) -> u32 {
    unsafe { count(table).read() }
}
pub(super) unsafe fn get(table: Ptr, i: u32) -> Ptr {
    unsafe {
        let items = entries(table);
        if i >= array::get_length(items) {
            NULL
        } else {
            Entries::at(items, i).cast::<Ptr>().read()
        }
    }
}
pub(super) unsafe fn index(table: Ptr, mut entry: Ptr) -> i32 {
    unsafe { Entries::index_of(entries(table), ptr::addr_of_mut!(entry).cast()) }
}
pub(super) unsafe fn last(table: Ptr) -> Ptr {
    unsafe { get(table, array::get_length(entries(table)).wrapping_sub(1)) }
}

// An absent name yields a shared read-only empty array, as in GetIndexes.
// Its header has null data and zero length and capacity.
static EMPTY: [usize; 4] = [0; 4];
pub(super) unsafe fn indexes(table: Ptr, namespace: Ptr, name: Ptr) -> Ptr {
    unsafe {
        let cursor = Names::locate_name(table, namespace, name);
        if cursor.is_null() {
            ptr::addr_of!(EMPTY).cast_mut().cast()
        } else {
            Names::value(table, cursor)
        }
    }
}
pub(super) unsafe fn first_index(table: Ptr, namespace: Ptr, name: Ptr) -> i32 {
    unsafe {
        let ids = indexes(table, namespace, name);
        if array::get_length(ids) == 0 {
            -1
        } else {
            List::at(ids, 0).cast::<u32>().read() as i32
        }
    }
}
unsafe fn of_type<const FIELD: usize>(table: Ptr, namespace: Ptr, name: Ptr, ty: Ptr) -> i32 {
    unsafe {
        let ids = indexes(table, namespace, name);
        for i in 0..array::get_length(ids) {
            let idx = List::at(ids, i).cast::<u32>().read();
            let entry = get(table, idx);
            if !entry.is_null() && as_datatype::as_c_data_type_equal(entry.add(FIELD), ty) {
                return idx as i32;
            }
        }
        -1
    }
}
pub(super) unsafe fn first(table: Ptr, namespace: Ptr, name: Ptr) -> Ptr {
    unsafe { get(table, first_index(table, namespace, name) as u32) }
}
pub(super) unsafe fn filtered_index(table: Ptr, namespace: Ptr, name: Ptr, ty: Ptr) -> i32 {
    // asCGlobalProperty::type
    unsafe { of_type::<24>(table, namespace, name, ty) }
}
pub(super) unsafe fn filtered(table: Ptr, namespace: Ptr, name: Ptr, ty: Ptr) -> Ptr {
    // sGlobalVariableDescription::datatype
    unsafe { get(table, of_type::<56>(table, namespace, name, ty) as u32) }
}

unsafe fn lookup<const NS: usize, const NAME: usize>(table: Ptr, entry: Ptr) -> Ptr {
    unsafe { Names::locate_name(table, entry.add(NS).cast::<Ptr>().read(), entry.add(NAME)) }
}

pub(super) unsafe fn put<const NS: usize, const NAME: usize>(table: Ptr, mut entry: Ptr) -> u32 {
    unsafe {
        let items = entries(table);
        let mut idx = array::get_length(items);
        let id = ptr::addr_of_mut!(idx).cast();
        let cursor = lookup::<NS, NAME>(table, entry);
        if cursor.is_null() {
            let mut name = MaybeUninit::<Qualified>::uninit();
            let key = name.as_mut_ptr().cast();
            Qualified::init_pair(key, entry.add(NS).cast::<Ptr>().read(), entry.add(NAME));
            let mut ids = MaybeUninit::<Indexes>::uninit();
            let list = ids.as_mut_ptr().cast();
            List::reserve(list, 1);
            List::push_last(list, id);
            Names::insert(table, key, list);
            List::destroy(list);
            Qualified::destroy(key);
        } else {
            List::push_last(Names::value(table, cursor), id);
        }
        Entries::push_last(items, ptr::addr_of_mut!(entry).cast());
        *count(table) += 1;
        idx
    }
}

pub(super) unsafe fn erase<const NS: usize, const NAME: usize>(table: Ptr, mut idx: u32) -> bool {
    unsafe {
        let entry = get(table, idx);
        if entry.is_null() {
            return false;
        }
        let cursor = lookup::<NS, NAME>(table, entry);
        if !cursor.is_null() {
            let list = Names::value(table, cursor);
            List::remove_value(list, ptr::addr_of_mut!(idx).cast());
            if array::get_length(list) == 0 {
                Names::erase(table, cursor)
            }
        }
        let items = entries(table);
        let tail = Entries::pop_last(items);
        let mut old = array::get_length(items);
        if idx != old {
            Entries::at(items, idx).cast::<Ptr>().write(tail);
            let cursor = lookup::<NS, NAME>(table, tail);
            if !cursor.is_null() {
                let list = Names::value(table, cursor);
                let pos = List::index_of(list, ptr::addr_of_mut!(old).cast());
                if pos >= 0 {
                    List::at(list, pos as u32).cast::<u32>().write(idx);
                }
            }
        }
        *count(table) -= 1;
        true
    }
}
#[inline]
unsafe fn owner(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}
#[inline]
unsafe fn position(it: Ptr) -> *mut u32 {
    unsafe { it.add(offset_of!(Iter, index)).cast() }
}

unsafe fn advance(it: Ptr, mut i: u32, step: u32) -> Ptr {
    unsafe {
        let table = owner(it);
        let n = array::get_length(entries(table));
        while i < n && get(table, i).is_null() {
            i = i.wrapping_add(step);
        }
        position(it).write(i);
        it
    }
}
pub(super) unsafe fn list(dst: Ptr, table: Ptr) {
    unsafe {
        dst.cast::<Ptr>().write(table);
        advance(dst, 0, 1);
    }
}
pub(super) unsafe fn assign(it: Ptr, other: Ptr) -> Ptr {
    unsafe {
        it.cast::<Ptr>().write(owner(other));
        position(it).write(position(other).read());
    }
    it
}
pub(super) unsafe fn current(it: Ptr) -> Ptr {
    unsafe { get(owner(it), position(it).read()) }
}
pub(super) unsafe fn valid(it: Ptr) -> bool {
    unsafe { !current(it).is_null() }
}
pub(super) unsafe fn next(it: Ptr, _post: i32) -> Ptr {
    unsafe { advance(it, position(it).read().wrapping_add(1), 1) }
}
pub(super) unsafe fn prev(it: Ptr, _post: i32) -> Ptr {
    unsafe { advance(it, position(it).read().wrapping_sub(1), u32::MAX) }
}
pub(super) unsafe fn current_index(it: Ptr) -> i32 {
    unsafe { position(it).read() as i32 }
}

#[cfg(test)]
mod tests {
    use super::super::as_string;
    use super::*;

    #[test]
    fn overload_order_survives_dense_removal_and_table_swap() {
        // Namespace pointer followed by an SDK string, as in a name pair.
        let mut declarations = [[0usize; 4]; 10];
        let mut first_table = MaybeUninit::<Table>::uninit();
        let mut other_table = MaybeUninit::<Table>::uninit();
        let a = first_table.as_mut_ptr().cast::<u8>();
        let b = other_table.as_mut_ptr().cast::<u8>();
        let mut symbols = [NULL; 10];
        let text = b"long global name with heap storage";
        unsafe {
            init(a);
            init(b);
            for (i, storage) in declarations.iter_mut().enumerate() {
                let entry = storage.as_mut_ptr().cast::<u8>();
                symbols[i] = entry;
                entry.cast::<Ptr>().write(if i == 1 { b } else { a });
                as_string::from_bytes(entry.add(8), text.as_ptr().cast_mut(), text.len() as u64);
                put::<0, 8>(if i == 9 { b } else { a }, entry);
            }
            let name = symbols[0].add(8);
            assert_eq!(first(a, b, name), symbols[1]);
            assert_eq!(first(a, a, name), symbols[0]);
            assert_eq!(first(b, a, name), symbols[9]);
            assert!(erase::<0, 8>(a, 0));
            assert_eq!(get(a, 0), symbols[8]);
            assert_eq!(first(a, a, name), symbols[2]);
            assert_eq!(index(a, symbols[8]), 0);
            let ids = indexes(a, a, name);
            assert_eq!(array::get_length(ids), 7);
            assert_eq!(List::at(ids, 6).cast::<u32>().read(), 0);
            assert!(erase::<0, 8>(a, 1));
            assert_eq!(first_index(a, b, name), -1);
            assert_eq!(index(a, symbols[7]), 1);
            swap(a, b);
            assert_eq!(size(a), 1);
            assert_eq!(size(b), 7);
            assert_eq!(first(a, a, name), symbols[9]);
            assert_eq!(first(b, a, name), symbols[2]);
            let mut cursor = MaybeUninit::<Iter>::uninit();
            let i = cursor.as_mut_ptr().cast();
            list(i, b);
            for k in [8, 7, 2, 3, 4, 5, 6] {
                assert!(valid(i));
                assert_eq!(current(i), symbols[k]);
                next(i, 0);
            }
            assert!(!valid(i));
            prev(i, 0);
            assert_eq!(current(i), symbols[6]);
            clear(b);
            assert_eq!(first(b, a, name), NULL);
            assert!(!erase::<0, 8>(b, 0));
            dispose(a);
            dispose(b);
            for p in symbols {
                as_string::destroy(p.add(8))
            }
        }
    }
}
