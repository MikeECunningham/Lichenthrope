/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered version of Bullet 2.89 btHashedOverlappingPairCache (Erin Catto
//! and Pierre Terdiman). Native aligned arrays retain the storage, virtual
//! callbacks and collision algorithm ownership. The hash chains and indices
//! are maintained here, including the swap removal used during dispatch.

use std::{cmp::Reverse, ffi::c_void, ptr, slice};

const NONE: i32 = -1;

// Only the prefix through m_uniqueId is needed. No proxy is copied by value.
#[repr(C)]
pub(super) struct Proxy {
    pub(super) client: *mut c_void,
    pub(super) group: i32,
    pub(super) mask: i32,
    pub(super) uid: i32,
}
impl Proxy {
    // Both sides must accept the other's group. A mask of -1
    // includes every bit, including the signed high group bit.
    #[inline]
    pub(super) fn admits(&self, group: i32, mask: i32) -> bool {
        self.group & mask != 0 && group & self.mask != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Pair {
    pub(super) a: *mut Proxy,
    pub(super) b: *mut Proxy,
    pub(super) algorithm: *mut c_void,
    pub(super) data: *mut c_void,
}

// Free the algorithm while the pair still identifies its owners. The
// destructor can return manifolds to the dispatcher synchronously.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_pair_cache_release(
    pair: *mut Pair,
    ctx: *mut c_void,
    free: extern "C" fn(*mut c_void, *mut c_void),
) {
    unsafe {
        let algorithm = (*pair).algorithm;
        if !algorithm.is_null() {
            free(ctx, algorithm);
            (*pair).algorithm = ptr::null_mut();
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_pair_filter(pair: &Pair, proxy: *mut Proxy, remove: bool) -> i32 {
    if pair.a != proxy && pair.b != proxy {
        0
    } else if remove {
        2
    } else {
        1
    }
}

// A sorted cache permits duplicate entries until the deferred cleanup.
// Its findPair uses identity, not just the UIDs in the hashed cache.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_sorted_find(
    pairs: *const Pair,
    count: i32,
    mut a: *mut Proxy,
    mut b: *mut Proxy,
) -> i32 {
    if count <= 0 || a.is_null() || b.is_null() {
        return NONE;
    }
    if unsafe { (*a).uid >= (*b).uid } {
        std::mem::swap(&mut a, &mut b);
    }
    unsafe { slice::from_raw_parts(pairs, count as usize) }
        .iter()
        .position(|p| p.a == a && p.b == b)
        .map_or(NONE, |i| i as i32)
}

#[unsafe(no_mangle)]
extern "C" fn lich_sorted_process(
    count: i32,
    ctx: *mut c_void,
    visit: extern "C" fn(*mut c_void, i32) -> Visit,
) {
    process(count, None, |i| visit(ctx, i));
}

// Use the last constructed entry. Capacity can be much larger than the
// live prefix in a nondeferred sorted cache.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_sorted_erase(pairs: *mut Pair, count: i32, index: i32) {
    if (0..count - 1).contains(&index) {
        unsafe {
            ptr::copy_nonoverlapping(pairs.add(count as usize - 1), pairs.add(index as usize), 1)
        };
    }
}

trait Indices {
    fn ids(&self) -> (i32, i32);
}

// Unlike the broadphase, compound pairs map a child from the first body
// to a child from the second. (0, 1) and (1, 0) must never be merged.
#[repr(C)]
pub(super) struct ChildPair {
    pub(super) a: i32,
    pub(super) b: i32,
    pub(super) data: std::mem::MaybeUninit<*mut c_void>,
}
impl Indices for ChildPair {
    fn ids(&self) -> (i32, i32) {
        (self.a, self.b)
    }
}

impl Indices for Pair {
    fn ids(&self) -> (i32, i32) {
        // The broadphase owns both proxies while the pair is live. The
        // sorting code also accepts null proxies and orders them at -1.
        let id = |proxy: *mut Proxy| {
            if proxy.is_null() {
                -1
            } else {
                unsafe { (*proxy).uid }
            }
        };
        (id(self.a), id(self.b))
    }
}

// Snapshot of the three btAlignedObjectArray buffers. The adapter refreshes
// these pointers after expansions. No slices survive a callback into Bullet.
#[repr(C)]
struct Table<P = Pair> {
    pairs: *mut P,
    heads: *mut i32,
    next: *mut i32,
    count: i32,
    slots: i32,
    mask: u32,
}

#[repr(C)]
struct Lookup {
    a: *mut Proxy,
    b: *mut Proxy,
    hash: u32,
    index: i32,
}

// Thomas Wang's integer hash, including the overlap of bits when a > 65535.
fn hash((a, b): (i32, i32)) -> u32 {
    int_hash((a as u32) | ((b as u32) << 16))
}

pub(super) fn int_hash(mut key: u32) -> u32 {
    key = key.wrapping_add(!(key << 15));
    key ^= key >> 10;
    key = key.wrapping_add(key << 3);
    key ^= key >> 6;
    key = key.wrapping_add(!(key << 11));
    key ^ (key >> 16)
}

struct Chains<'a> {
    heads: &'a mut [i32],
    next: &'a mut [i32],
}

impl Chains<'_> {
    fn insert(&mut self, bucket: usize, index: usize) {
        self.next[index] = self.heads[bucket];
        self.heads[bucket] = index as i32;
    }

    fn unlink(&mut self, bucket: usize, index: usize) {
        let mut current = self.heads[bucket];
        if current == index as i32 {
            self.heads[bucket] = self.next[index];
        } else {
            while self.next[current as usize] != index as i32 {
                current = self.next[current as usize];
            }
            self.next[current as usize] = self.next[index];
        }
    }
}

impl<P: Indices> Table<P> {
    fn pairs(&self) -> &[P] {
        if self.count == 0 {
            return &[];
        }
        // growTables passes only the initialized prefix, without the slot
        // reserved by expandNonInitializing for the pending insertion.
        unsafe { slice::from_raw_parts(self.pairs, self.count as usize) }
    }

    fn find(&self, ids: (i32, i32), hash: u32) -> i32 {
        let bucket = hash & self.mask;
        let mut index = NONE;
        if bucket < self.slots as u32 {
            let pairs = self.pairs();
            let next = unsafe { slice::from_raw_parts(self.next, self.slots as usize) };
            index = unsafe { *self.heads.add(bucket as usize) };
            while index != NONE && pairs[index as usize].ids() != ids {
                index = next[index as usize];
            }
        }
        index
    }

    fn grow(&mut self) {
        let mask = self.mask;
        let count = self.count as usize;
        let pairs = self.pairs;
        let mut chains = self.chains();
        chains.heads.fill(NONE);
        chains.next.fill(NONE);
        for i in 0..count {
            let ids = unsafe { (*pairs.add(i)).ids() };
            chains.insert((hash(ids) & mask) as usize, i);
        }
    }

    fn fill_gap(&mut self, index: i32) {
        let last = (self.count - 1) as usize;
        let index = index as usize;
        if index == last {
            return;
        }
        let pairs = self.pairs;
        let bucket = (hash(self.pairs()[last].ids()) & self.mask) as usize;
        let mut chains = self.chains();
        chains.unlink(bucket, last);
        // Both pair types are trivially copyable, including the user-data union.
        unsafe { ptr::copy_nonoverlapping(pairs.add(last), pairs.add(index), 1) };
        chains.insert(bucket, index);
    }

    fn chains(&mut self) -> Chains<'_> {
        // The two nonempty int arrays have equal lengths. Mutating their
        // entries never resizes either array or the pair storage.
        unsafe {
            Chains {
                heads: slice::from_raw_parts_mut(self.heads, self.slots as usize),
                next: slice::from_raw_parts_mut(self.next, self.slots as usize),
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_pairs_find(
    table: &Table,
    mut a: *mut Proxy,
    mut b: *mut Proxy,
) -> Lookup {
    let mut ids = unsafe { ((*a).uid, (*b).uid) };
    if ids.0 > ids.1 {
        std::mem::swap(&mut a, &mut b);
        ids = (ids.1, ids.0);
    }
    let hash = hash(ids);
    let index = table.find(ids, hash);
    Lookup { a, b, hash, index }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_pairs_grow(table: &mut Table) {
    table.grow();
}

#[unsafe(no_mangle)]
extern "C" fn lich_pairs_insert(table: &mut Table, key: u32, index: i32) {
    let bucket = (key & table.mask) as usize;
    table.chains().insert(bucket, index as usize);
}

#[unsafe(no_mangle)]
extern "C" fn lich_pairs_unlink(table: &mut Table, key: u32, index: i32) {
    let bucket = (key & table.mask) as usize;
    table.chains().unlink(bucket, index as usize);
}

// Bullet notifies ghost objects after unlinking but before filling the hole.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_pairs_fill_gap(table: &mut Table, index: i32) {
    table.fill_gap(index);
}

#[unsafe(no_mangle)]
extern "C" fn lich_child_find(table: &Table<ChildPair>, a: i32, b: i32) -> i32 {
    table.find((a, b), hash((a, b)))
}

#[unsafe(no_mangle)]
extern "C" fn lich_child_grow(table: &mut Table<ChildPair>) {
    table.grow();
}

#[unsafe(no_mangle)]
extern "C" fn lich_child_insert(table: &mut Table<ChildPair>, a: i32, b: i32) {
    let bucket = (hash((a, b)) & table.mask) as usize;
    let index = (table.count - 1) as usize;
    table.chains().insert(bucket, index);
}

#[unsafe(no_mangle)]
extern "C" fn lich_child_remove(table: &mut Table<ChildPair>, a: i32, b: i32, index: i32) {
    let bucket = (hash((a, b)) & table.mask) as usize;
    table.chains().unlink(bucket, index as usize);
    table.fill_gap(index);
}

#[repr(C)]
struct Visit {
    removed: i32,
    size: i32,
}

fn process(mut size: i32, order: Option<&[(i32, i32, i32)]>, mut visit: impl FnMut(i32) -> Visit) {
    let mut i = 0;
    loop {
        let index = if let Some(sorted) = order {
            let Some(&(_, _, index)) = sorted.get(i as usize) else {
                break;
            };
            // The sorted list holds original indices. A removal can retire
            // an index before its turn; never address a popped array entry.
            if index >= size {
                i += 1;
                continue;
            }
            index
        } else {
            if i >= size {
                break;
            }
            i
        };
        let result = visit(index);
        size = result.size;
        if result.removed == 0 {
            i += 1;
        }
        // After swap removal, process the incoming pair at this index.
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_pairs_process(
    table: &Table,
    deterministic: i32,
    ctx: *mut c_void,
    visit: extern "C" fn(*mut c_void, i32) -> Visit,
) {
    let order = (deterministic != 0).then(|| {
        let mut sorted: Vec<_> = table
            .pairs()
            .iter()
            .enumerate()
            .map(|(i, pair)| {
                let (a, b) = pair.ids();
                (a, b, i as i32)
            })
            .collect();
        // Original index resolves ties even if a custom cache repeats a UID.
        sorted.sort_unstable_by_key(|&(a, b, i)| (Reverse((a, b)), i));
        sorted
    });
    process(table.count, order.as_deref(), |index| visit(ctx, index));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_pairs_sort(
    table: &Table,
    ctx: *mut c_void,
    rebuild: extern "C" fn(*mut c_void, *mut Proxy, *mut Proxy, i32),
) {
    // Rebuild rather than permute records in place: removing every pair
    // also frees algorithms and preserves ghost-object notifications.
    let mut snapshot = table.pairs().to_vec();
    for pair in &snapshot {
        rebuild(ctx, pair.a, pair.b, 0);
    }
    // Removing entries doesn't shrink the native array capacity.
    unsafe { ptr::write_bytes(table.next, 0xff, table.slots as usize) };
    // Algorithms have already been freed. Proxy IDs determine the order,
    // with insertion order retained for ties.
    snapshot.sort_by_key(|pair| Reverse(pair.ids()));
    for pair in snapshot {
        rebuild(ctx, pair.a, pair.b, 1);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_pairs_order_deferred(pairs: *mut Pair, count: i32) {
    if count < 2 {
        return;
    }
    // The sorted DBVT cache may have a live pair followed by fresh
    // duplicates. Keep the entry with the cached algorithm first so the
    // duplicate-removal pass retains its warm-start state. For
    // equal keys preserve insertion order, independent of pool allocation.
    let pairs = unsafe { slice::from_raw_parts_mut(pairs, count as usize) };
    pairs.sort_by_key(|pair| Reverse((pair.ids(), !pair.algorithm.is_null())));
}

// Sorted caches can contain multiple records for a single overlap.
// Clean every obsolete algorithm before compacting the array. No
// references into the live cache cross a dispatcher callback.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_pairs_deferred(
    pairs: *mut Pair,
    count: i32,
    ctx: *mut c_void,
    read: extern "C" fn(*mut c_void, i32) -> super::dbvt::Pair,
    clean: extern "C" fn(*mut c_void, i32),
) -> i32 {
    unsafe { lich_pairs_order_deferred(pairs, count) };
    let mut last = (ptr::null_mut(), ptr::null_mut());
    let mut live = 0usize;
    for i in 0..count {
        unsafe {
            let pair = pairs.add(i as usize);
            let key = ((*pair).a, (*pair).b);
            let duplicate = key == last;
            last = key;
            if duplicate || key.0.is_null() || key.1.is_null() || !read(ctx, i).intersects() {
                clean(ctx, i);
                (*pair).a = ptr::null_mut();
                (*pair).b = ptr::null_mut();
            } else {
                live += 1;
            }
        }
    }
    // Stable sort keeps the relative order of retained pairs and moves
    // cleared records behind them, as required by deferred DBVT cleanup.
    unsafe { lich_pairs_order_deferred(pairs, count) };
    live as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deferred_pair_ties_keep_warm_entries_in_input_order_under_reallocation() {
        fn order(reverse: bool) -> Vec<u8> {
            let mut proxies = [1, 2, 3].map(|uid| Proxy {
                client: ptr::null_mut(),
                group: 1,
                mask: 1,
                uid,
            });
            let mut handles = [0u8, 0];
            let mut labels = [0u8, 1, 2, 3, 4, 5];
            let mut algorithms = handles.each_mut().map(|value| ptr::from_mut(value).cast());
            if reverse {
                algorithms.reverse();
                proxies.reverse();
            }
            let mut ids = proxies.each_mut().map(ptr::from_mut);
            if reverse {
                ids.reverse();
            }
            let [a, b, c] = ids;
            let none = ptr::null_mut();
            let mut pairs = [
                (a, b, none),
                (a, b, algorithms[0]),
                (b, c, none),
                (a, b, algorithms[1]),
                (a, c, none),
                (ptr::null_mut(), ptr::null_mut(), none),
            ]
            .map(|(a, b, algorithm)| Pair {
                a,
                b,
                algorithm,
                data: ptr::null_mut(),
            });
            for (pair, label) in pairs.iter_mut().zip(&mut labels) {
                pair.data = ptr::from_mut(label).cast();
            }
            unsafe {
                lich_pairs_order_deferred(pairs.as_mut_ptr(), pairs.len() as i32);
                pairs.iter().map(|p| *p.data.cast::<u8>()).collect()
            }
        }
        assert_eq!(order(false), [2, 4, 1, 3, 0, 5]);
        assert_eq!(order(false), order(true));
    }

    #[test]
    fn child_indices_are_directional_even_when_hashes_collide() {
        let mut pairs = [(1, 2), (2, 1), (1, 65538)].map(|(a, b)| ChildPair {
            a,
            b,
            data: std::mem::MaybeUninit::uninit(),
        });
        let mut heads = [0; 4];
        let mut next = [0; 4];
        let mut table = Table {
            pairs: pairs.as_mut_ptr(),
            heads: heads.as_mut_ptr(),
            next: next.as_mut_ptr(),
            count: 2,
            slots: 4,
            mask: 3,
        };
        lich_child_grow(&mut table);
        table.count = 3;
        lich_child_insert(&mut table, 1, 65538);
        assert_eq!(lich_child_find(&table, 2, 1), 1);
        assert_eq!(lich_child_find(&table, 1, 2), 0);
        lich_child_remove(&mut table, 1, 2, 0);
        table.count = 2;
        assert_eq!(lich_child_find(&table, 1, 2), NONE);
        assert_eq!(lich_child_find(&table, 1, 65538), 0);
        assert_eq!(lich_child_find(&table, 2, 1), 1);
    }

    #[test]
    fn bullet_hash_uses_unsigned_wrap_and_full_first_id() {
        assert_eq!(hash((0, 0)), 0x4636_b9c9);
        assert_eq!(hash((1, 2)), 0x9262_df0e);
        assert_eq!(hash((-1, 9)), 0xdc8b_039a);
        assert_eq!(hash((65538, 65541)), 0x7a77_cb5b);
    }

    #[test]
    fn growth_and_swap_removal_preserve_colliding_pairs_and_payload() {
        let mut proxies = [1, 2, 65538, 131074, 196610].map(|uid| Proxy {
            client: ptr::null_mut(),
            group: 1,
            mask: 1,
            uid,
        });
        let [a, b, c, d, e] = proxies.each_mut().map(ptr::from_mut);
        let mut pairs = [b, c, d, e].map(|proxy| Pair {
            a,
            b: proxy,
            algorithm: ptr::null_mut(),
            data: proxy.cast(),
        });
        let mut heads = [0; 8];
        let mut next = [0; 8];
        let mut table = Table {
            pairs: pairs.as_mut_ptr(),
            heads: heads.as_mut_ptr(),
            next: next.as_mut_ptr(),
            count: 3,
            slots: 8,
            mask: 7,
        };
        unsafe { lich_pairs_grow(&mut table) };
        let bucket = hash((1, 2)) as usize & 7;
        assert_eq!(heads[bucket], 2);
        assert_eq!(next, [-1, 0, 1, -1, -1, -1, -1, -1]);
        lich_pairs_insert(&mut table, hash((1, 196610)), 3);
        table.count = 4;
        let key = unsafe { lich_pairs_find(&table, c, a) };
        assert_eq!((key.a, key.b, key.index), (a, c, 1));
        lich_pairs_unlink(&mut table, key.hash, key.index);
        assert_eq!(unsafe { lich_pairs_find(&table, c, a) }.index, NONE);
        unsafe { lich_pairs_fill_gap(&mut table, key.index) };
        table.count -= 1;
        assert_eq!(heads[bucket], 1);
        assert_eq!(next[..3], [-1, 2, 0]);
        assert_eq!(pairs[1].data, e.cast());
        for (i, proxy) in [b, e, d].into_iter().enumerate() {
            assert_eq!(unsafe { lich_pairs_find(&table, proxy, a) }.index, i as i32);
        }
    }

    #[test]
    fn normal_traversal_checks_incoming_records_before_advancing() {
        let mut live = vec![0, 1, 2, 3, 4];
        let mut log = Vec::new();
        process(5, None, |index| {
            let value = live[index as usize];
            log.push(value);
            let remove = value % 2 == 0;
            if remove {
                live.swap_remove(index as usize);
            }
            Visit {
                removed: i32::from(remove),
                size: live.len() as i32,
            }
        });
        assert_eq!(log, [0, 4, 3, 1, 2]);
        assert_eq!(live, [3, 1]);
    }

    #[test]
    fn deterministic_removals_never_visit_retired_indices() {
        let mut live = vec![1, 2, 3];
        let mut log = Vec::new();
        let order = [(3, 4, 2), (2, 4, 0), (1, 4, 1)];
        process(3, Some(&order), |index| {
            log.push(live.swap_remove(index as usize));
            Visit {
                removed: 1,
                size: live.len() as i32,
            }
        });
        assert_eq!(log, [3, 1, 2]);
    }
}

#[path = "child_cache.rs"]
pub(super) mod children;

#[path = "pair_api.rs"]
pub(super) mod api;
