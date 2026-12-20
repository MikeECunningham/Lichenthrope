// Copyright Malte Skarupke 2017. Modified for Lichenthrope.
// SPDX-License-Identifier: BSL-1.0
// See game/FLAT-HASH-LICENSE.txt.
//! Mutations of the engine's flat tables. Iterate the old array in address
//! order on growth, including after a partial displacement. All allocators
//! here are stateless. Only the text keys have self-referential storage.
use super::super::element::{delete_bytes, new_bytes};
use super::{Kind, Kind::*, Table, distance};
use crate::{Ptr, text};
use std::{mem::MaybeUninit, ptr};

#[repr(align(8))]
struct Pending([MaybeUninit<u8>; 280]);

impl Kind {
    const fn mapped(self) -> usize {
        match self {
            Bone | Label => 32,
            Patch => 16,
            Timed => 0,
            Number => 4,
            Samples | Mod => 8,
        }
    }

    // The source is consumed. A vector's three words and all scalar values
    // can move directly. Never copy a small string's pointer to its new home.
    unsafe fn relocate(self, dst: Ptr, src: Ptr) {
        unsafe {
            let n = self.stride() - self.align();
            if matches!(self, Label | Bone) {
                text::move_to(dst, src);
                text::destroy(src);
                ptr::copy_nonoverlapping(src.add(32), dst.add(32), n - 32);
            } else {
                ptr::copy_nonoverlapping(src, dst, n);
            }
        }
    }

    unsafe fn swap(self, x: Ptr, y: Ptr) {
        unsafe {
            if matches!(self, Label | Bone) {
                let mut tmp = MaybeUninit::<[u64; 5]>::uninit();
                let tmp = tmp.as_mut_ptr().cast();
                self.relocate(tmp, x);
                self.relocate(x, y);
                self.relocate(y, tmp);
            } else {
                ptr::swap_nonoverlapping(x, y, self.stride() - self.align());
            }
        }
    }

    unsafe fn grow(self, t: &mut Table) {
        unsafe {
            let buckets = if t.mask == 0 { 4 } else { (t.mask + 1) * 2 };
            self.rebuild(t, buckets);
        }
    }

    unsafe fn rebuild(self, t: &mut Table, requested: usize) {
        unsafe {
            let minimum = (t.length as f64 / f64::from(t.factor)).ceil() as usize;
            let buckets = requested.max(minimum).max(2).next_power_of_two();
            if t.mask + 1 == buckets {
                return;
            }
            let shift = buckets.leading_zeros() as u8 + 1;
            let probes = (buckets.ilog2() as i8).max(4);
            let stride = self.stride();
            let slots = buckets + probes as usize;
            let len = slots
                .checked_mul(stride)
                .expect("flat table allocation overflow");
            let array = new_bytes(len);
            for index in 0..slots - 1 {
                array.add(index * stride).cast::<i8>().write(-1);
            }
            array.add((slots - 1) * stride).write(0);
            let old = std::mem::replace(
                t,
                Table {
                    entries: array,
                    mask: buckets - 1,
                    shift,
                    probes,
                    factor: t.factor,
                    length: 0,
                },
            );
            if old.mask != 0 {
                let mut at = old.entries;
                let end = old.end(stride);
                while at != end {
                    if distance(at) >= 0 {
                        self.insert(t, at.add(self.align()));
                    }
                    at = at.add(stride);
                }
                delete_bytes(old.entries, (old.mask + old.probes as usize + 1) * stride);
            }
        }
    }

    // The pending value owns its resources and either takes a slot or is
    // discarded as a duplicate. The returned pointer always denotes the
    // original key, even when several lower-distance entries are displaced.
    unsafe fn insert(self, t: &mut Table, pending: Ptr) -> (Ptr, bool) {
        unsafe {
            let pos = self.probe(t, pending);
            self.place(t, pending, pos)
        }
    }

    unsafe fn place(
        self,
        t: &mut Table,
        pending: Ptr,
        (at, mut d, found): (Ptr, i8, bool),
    ) -> (Ptr, bool) {
        unsafe {
            if found {
                self.destroy(pending);
                return (at, false);
            }
            if t.mask == 0
                || d == t.probes
                || (t.length + 1) as f64 > (t.mask + 1) as f64 * f64::from(t.factor)
            {
                self.grow(t);
                return self.insert(t, pending);
            }
            let stride = self.stride();
            let offset = self.align();
            let mut slot = at;
            loop {
                let other = distance(slot);
                if other < 0 {
                    self.relocate(slot.add(offset), pending);
                    slot.cast::<i8>().write(d);
                    t.length += 1;
                    return (at, true);
                }
                if other < d {
                    slot.cast::<i8>().write(d);
                    self.swap(slot.add(offset), pending);
                    d = other;
                }
                d += 1;
                if d == t.probes {
                    // Restore the unplaced value to the original spot.
                    // Rehash computes its true distance from the key.
                    self.swap(at.add(offset), pending);
                    self.grow(t);
                    return self.insert(t, pending);
                }
                slot = slot.add(stride);
            }
        }
    }

    pub(crate) unsafe fn index(self, object: Ptr, key: Ptr, take: bool) -> Ptr {
        unsafe {
            let t = &mut *object.cast::<Table>();
            let pos = self.probe(t, key);
            let slot = if pos.2 {
                pos.0
            } else {
                let mut temp = Pending([MaybeUninit::uninit(); 280]);
                let value = temp.0.as_mut_ptr().cast::<u8>();
                let mapped = value.add(self.mapped());
                match self {
                    Bone | Label => {
                        if take {
                            text::move_to(value, key)
                        } else {
                            text::copy(value, key)
                        }
                        mapped.write_bytes(0, if matches!(self, Bone) { 8 } else { 4 });
                    }
                    Patch => {
                        ptr::copy_nonoverlapping(key, value, 12);
                        // Constructor leaves the radius unset until the
                        // surface is calculated. Ten empty vectors precede
                        // the center and the scalar radius.
                        mapped.write_bytes(0, 260);
                    }
                    Number | Samples => {
                        ptr::copy_nonoverlapping(key, value, 4);
                        mapped.write_bytes(0, if matches!(self, Number) { 4 } else { 24 });
                    }
                    _ => unreachable!(),
                }
                self.place(t, value, pos).0
            };
            slot.add(self.align() + self.mapped())
        }
    }
}

macro_rules! index {
    ($($method:ident => $kind:ident, $take:expr);*) => {$(
        #[inline]
        pub(crate) unsafe fn $method(object:Ptr,key:Ptr)->Ptr {
            unsafe { $kind.index(object,key,$take) }
        }
    )*};
}
index!(bone=>Bone,false; take_bone=>Bone,true; label=>Label,false; take_label=>Label,true;
       number=>Number,false; samples=>Samples,false; patch=>Patch,false);

pub(crate) unsafe fn insert_time(out: Ptr, table: Ptr, value: Ptr) {
    unsafe {
        let mut copy = value.cast::<[u32; 4]>().read();
        let (address, inserted) =
            Timed.insert(&mut *table.cast::<Table>(), copy.as_mut_ptr().cast());
        out.cast::<Ptr>().write(address);
        out.add(size_of::<Ptr>()).write(inserted as u8);
    }
}

pub(crate) unsafe fn insert_module(out: Ptr, table: Ptr, _hint: Ptr, value: Ptr) {
    unsafe {
        let mut copy = MaybeUninit::<[usize; 2]>::uninit();
        ptr::copy_nonoverlapping(value, copy.as_mut_ptr().cast(), 16);
        let (address, _) = Mod.insert(&mut *table.cast::<Table>(), copy.as_mut_ptr().cast());
        out.cast::<Ptr>().write(address);
    }
}

pub(crate) unsafe fn erase_time(out: Ptr, table: Ptr, iterator: Ptr) {
    unsafe {
        let current = iterator.cast::<Ptr>().read();
        let mut hole = current;
        let t = &mut *table.cast::<Table>();
        t.length -= 1;
        loop {
            let next = hole.add(Timed.stride());
            let d = distance(next);
            if d <= 0 {
                break;
            }
            Timed.relocate(hole.add(4), next.add(4));
            hole.cast::<i8>().write(d - 1);
            hole = next;
        }
        hole.cast::<i8>().write(-1);
        // The result is a lazy convertible_to_iterator. The caller can
        // discard it without scanning to the next occupied position.
        out.cast::<Ptr>().write(current);
    }
}

/// Visit each calculated patch exactly once, including displaced neighbours.
/// The predicate may update the timestamp but must not mutate the table.
pub(crate) unsafe fn retain_times(table: Ptr, mut keep: impl FnMut(Ptr) -> bool) {
    unsafe {
        let t = table.cast::<Table>();
        let stride = Timed.stride();
        let end = (*t).end(stride);
        let mut slot = super::scan((*t).entries, stride);
        while slot != end {
            if keep(slot.add(Timed.align())) {
                slot = slot.add(stride);
            } else {
                // Deletion shifts the rest of the probe chain back one slot.
                // Advancing first could skip a patch or erase an empty bucket.
                let cursor = (&raw mut slot).cast();
                erase_time(cursor, table, cursor);
            }
            slot = super::scan(slot, stride);
        }
    }
}

// The owner supplies the static zero-capacity table. The game owns
// both skeleton lifetimes. The comparison harness also exercises maps
// whose destructor belongs to the native SDK.
use super::super::empty_bone_table;

pub(crate) unsafe fn assign_bones(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        if dst == src {
            return dst;
        }
        Bone.clear(dst);
        let s = &*src.cast::<Table>();
        let t = &mut *dst.cast::<Table>();
        t.factor = s.factor;
        if s.length == 0 {
            retire_empty_buckets(t);
            return dst;
        }
        let desired = (s.length as f64 / f64::from(s.factor).min(0.5)).ceil() as usize;
        Bone.rebuild(t, desired.min(s.mask + 1));
        let end = s.end(Bone.stride());
        let mut entry = s.entries;
        while entry != end {
            if distance(entry) >= 0 {
                let p = entry.add(Bone.align());
                let mut item = MaybeUninit::<[u64; 5]>::uninit();
                let value = item.as_mut_ptr().cast::<u8>();
                text::copy(value, p);
                ptr::copy_nonoverlapping(p.add(32), value.add(32), 8);
                Bone.insert(t, value);
            }
            entry = entry.add(Bone.stride());
        }
        dst
    }
}

// Called only once the last live pair has been destroyed.
unsafe fn retire_empty_buckets(t: &mut Table) {
    debug_assert_eq!(t.length, 0);
    if t.mask != 0 {
        unsafe {
            delete_bytes(t.entries, (t.mask + t.probes as usize + 1) * Bone.stride());
            t.entries = empty_bone_table();
        }
        t.mask = 0;
        t.shift = 63;
        t.probes = 3;
    }
}

/// Restore the default flat table on a successful skeleton reload. Keeping
/// the previous allocation changes the order of later IK chain iteration.
pub(crate) unsafe fn reset_bones(table: Ptr) {
    unsafe {
        Bone.clear(table);
        let t = &mut *table.cast::<Table>();
        retire_empty_buckets(t);
        t.factor = 0.5;
    }
}

// A fresh cache shares a read-only array until the first insertion.
impl Kind {
    pub(crate) unsafe fn new_cache(self, dst: Ptr) {
        #[repr(C, align(8))]
        struct Empty<const N: usize>([[u8; N]; 4]);
        impl<const N: usize> Empty<N> {
            const fn sentinel() -> Self {
                let mut slots = [[0; N]; 4];
                slots[0][0] = 255;
                slots[1][0] = 255;
                slots[2][0] = 255;
                Self(slots)
            }
        }
        static MODS: Empty<24> = Empty::sentinel();
        static LABELS: Empty<48> = Empty::sentinel();
        static NUMBERS: Empty<12> = Empty::sentinel();
        static SAMPLES: Empty<40> = Empty::sentinel();
        static PATCHES: Empty<288> = Empty::sentinel();
        static TIMES: Empty<20> = Empty::sentinel();
        let entries = match self {
            Mod => MODS.0.as_ptr().cast::<u8>(),
            Label => LABELS.0.as_ptr().cast::<u8>(),
            Bone => unsafe { empty_bone_table().cast_const() },
            Number => NUMBERS.0.as_ptr().cast::<u8>(),
            Samples => SAMPLES.0.as_ptr().cast::<u8>(),
            Patch => PATCHES.0.as_ptr().cast::<u8>(),
            Timed => TIMES.0.as_ptr().cast::<u8>(),
        };
        // Insertion must grow a zero-mask table before the first write.
        unsafe {
            dst.cast::<Table>().write(Table {
                entries: entries.cast_mut(),
                mask: 0,
                shift: 63,
                probes: 3,
                factor: 0.5,
                length: 0,
            })
        }
    }

    pub(crate) unsafe fn release_cache(self, dst: Ptr) {
        unsafe {
            self.clear(dst);
            let table = &*dst.cast::<Table>();
            if table.mask != 0 {
                delete_bytes(
                    table.entries,
                    (table.mask + 1 + table.probes as usize) * self.stride(),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_seek_expires_colliding_patches_without_skips_or_double_erases() {
        unsafe {
            let mut storage = MaybeUninit::<Table>::uninit();
            let table = storage.as_mut_ptr().cast();
            Timed.new_cache(table);
            let t = storage.as_mut_ptr();
            for pass in 0..5 {
                for i in 0..128 {
                    let mut patch = [i, 4, 0, (pass as f32).to_bits()];
                    let (_, added) = Timed.insert(&mut *t, patch.as_mut_ptr().cast());
                    assert!(added);
                }
                let mut visited = [false; 128];
                retain_times(table, |patch| {
                    let i = patch.cast::<u32>().read() as usize;
                    assert!(!std::mem::replace(&mut visited[i], true));
                    patch.add(12).cast::<f32>().write(36.0);
                    i % 3 == 0
                });
                assert!(visited.into_iter().all(|v| v));
                assert_eq!((*t).length, 43);
                for i in (0..128).step_by(3) {
                    let mut duplicate = [i, 4, 0, 0.0_f32.to_bits()];
                    assert!(!Timed.insert(&mut *t, duplicate.as_mut_ptr().cast()).1);
                }
                retain_times(table, |_| false);
                assert_eq!((*t).length, 0);
                retain_times(table, |_| panic!("the patch cache should be empty"));
            }
            Timed.release_cache(table);
        }
    }
}
