// Copyright Malte Skarupke 2017. Modified for Lichenthrope.
// SPDX-License-Identifier: BSL-1.0
// See game/FLAT-HASH-LICENSE.txt.
//! Rust operations on the engine's ska::flat_hash_map and flat_hash_set.
//! The initial empty table is shared per instantiation. Lookups may start at
//! bucket 1 even when the mask is zero. The last spill slot is a sentinel
//! with distance zero, so iteration stops there without reading its payload.
use super::{
    cursor,
    hash::{Key, hash_bytes},
    owners,
    tree::lookup::bytes,
};
use crate::{Ptr, text};

#[path = "flat/mutation.rs"]
pub(crate) mod mutation;

#[repr(C)]
struct Table {
    entries: Ptr,
    mask: usize,
    shift: u8,
    probes: i8,
    factor: f32,
    length: usize,
}

const _: () = {
    assert!(size_of::<Table>() == 32);
    assert!(std::mem::offset_of!(Table, shift) == 16);
    assert!(std::mem::offset_of!(Table, probes) == 17);
    assert!(std::mem::offset_of!(Table, length) == 24);
};

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Bone,
    Label,
    Patch,
    Timed,
    Number,
    Samples,
    Mod,
}
use Kind::*;

#[inline]
unsafe fn distance(p: Ptr) -> i8 {
    unsafe { p.cast::<i8>().read() }
}

#[inline]
unsafe fn scan(mut p: Ptr, stride: usize) -> Ptr {
    unsafe {
        while distance(p) < 0 {
            p = p.add(stride);
        }
        p
    }
}

#[inline]
pub(crate) unsafe fn get<const ALIGN: usize>(it: Ptr) -> Ptr {
    unsafe { cursor(it).add(ALIGN) }
}

#[inline]
pub(crate) unsafe fn next<const STRIDE: usize>(it: Ptr) -> Ptr {
    unsafe {
        let current = cursor(it);
        it.cast::<Ptr>().write(scan(current.add(STRIDE), STRIDE));
        it
    }
}

#[inline]
pub(crate) unsafe fn post<const STRIDE: usize>(out: Ptr, it: Ptr, _tag: i32) {
    unsafe {
        let current = cursor(it);
        next::<STRIDE>(it);
        out.cast::<Ptr>().write(current);
    }
}

#[inline]
pub(crate) unsafe fn begin<const STRIDE: usize>(out: Ptr, table: Ptr) {
    unsafe {
        out.cast::<Ptr>()
            .write(scan((*table.cast::<Table>()).entries, STRIDE))
    }
}

#[inline]
pub(crate) unsafe fn end<const STRIDE: usize>(out: Ptr, table: Ptr) {
    unsafe {
        out.cast::<Ptr>()
            .write((*table.cast::<Table>()).end(STRIDE))
    }
}

impl Table {
    #[inline]
    fn end(&self, stride: usize) -> Ptr {
        self.entries
            .wrapping_add((self.mask + self.probes as usize) * stride)
    }
}

// Both patch tables identify cells by coordinates. A patch's last-used
// timestamp changes in place and must never affect its bucket.
fn float_key(n: f32) -> usize {
    if n == 0.0 {
        0
    } else {
        hash_bytes(&n.to_ne_bytes())
    }
}
#[inline]
fn fold(a: usize, b: usize) -> usize {
    a.wrapping_mul(31).wrapping_add(b)
}

impl Kind {
    const fn stride(self) -> usize {
        match self {
            Bone | Label => 48,
            Patch => 288,
            Timed => 20,
            Number => 12,
            Samples => 40,
            Mod => 24,
        }
    }
    const fn align(self) -> usize {
        match self {
            Timed | Number => 4,
            _ => 8,
        }
    }
    #[inline]
    unsafe fn code(self, key: Ptr) -> usize {
        unsafe {
            match self {
                Bone | Label => Key::Text.code(key),
                Number | Samples => Key::Signed.code(key),
                Mod => Key::Word.code(key),
                Patch | Timed => {
                    let coords = key.cast::<[i32; 3]>().read();
                    coords
                        .into_iter()
                        .fold(17, |a, k| fold(a, float_key(k as f32)))
                }
            }
        }
    }
    #[inline]
    unsafe fn matches(self, key: Ptr, stored: Ptr) -> bool {
        unsafe {
            match self {
                Bone | Label => bytes(key) == bytes(stored),
                Number | Samples => key.cast::<u32>().read() == stored.cast::<u32>().read(),
                Mod => key.cast::<Ptr>().read() == stored.cast::<Ptr>().read(),
                Patch | Timed => key.cast::<[i32; 3]>().read() == stored.cast::<[i32; 3]>().read(),
            }
        }
    }

    // A key is absent as soon as an entry is closer to its preferred slot
    // than this probe. Also return that position for insertion.
    #[inline]
    unsafe fn probe(self, t: &Table, key: Ptr) -> (Ptr, i8, bool) {
        unsafe { self.probe_by(t, self.code(key), |stored| self.matches(key, stored)) }
    }

    #[inline]
    unsafe fn probe_by(
        self,
        t: &Table,
        hash: usize,
        matches: impl Fn(Ptr) -> bool,
    ) -> (Ptr, i8, bool) {
        unsafe {
            let index = hash.wrapping_mul(11400714819323198485) >> t.shift;
            let mut it = t.entries.add(index * self.stride());
            let mut d = 0;
            while distance(it) >= d {
                if matches(it.add(self.align())) {
                    return (it, d, true);
                }
                d += 1;
                it = it.add(self.stride());
            }
            (it, d, false)
        }
    }
    #[inline]
    pub(crate) unsafe fn find(self, out: Ptr, object: Ptr, key: Ptr) {
        unsafe {
            let t = &*object.cast::<Table>();
            let (at, _, found) = self.probe(t, key);
            out.cast::<Ptr>()
                .write(if found { at } else { t.end(self.stride()) });
        }
    }

    /// The returned pair belongs to the table until its next mutation.
    #[inline]
    pub(crate) unsafe fn patch(table: Ptr, mut tile: [i32; 3]) -> Option<Ptr> {
        unsafe {
            let (it, _, found) = Patch.probe(&*table.cast::<Table>(), (&raw mut tile).cast());
            found.then(|| it.add(Patch.align()))
        }
    }

    // All DOPatch vertex, transform and index vectors have trivial elements.
    unsafe fn destroy(self, value: Ptr) {
        unsafe {
            match self {
                Bone | Label => text::destroy(value),
                Samples => owners::free(value.add(8)),
                Patch => {
                    for i in (0..10).rev() {
                        owners::free(value.add(24 + i * 24));
                    }
                }
                _ => (),
            }
        }
    }

    pub(crate) unsafe fn clear(self, object: Ptr) {
        unsafe {
            let t = &mut *object.cast::<Table>();
            let end = t.end(self.stride());
            let mut entry = t.entries;
            while entry != end {
                if distance(entry) >= 0 {
                    self.destroy(entry.add(self.align()));
                    entry.cast::<i8>().write(-1);
                }
                entry = entry.add(self.stride());
            }
            t.length = 0;
        }
    }
}

macro_rules! lookup {
    ($($method:ident => $kind:ident),*) => {$(
        #[inline]
        pub(crate) unsafe fn $method(dst:Ptr,owner:Ptr,key:Ptr) {
            unsafe { $kind.find(dst,owner,key) }
        }
    )*};
}
lookup!(bone=>Bone,label=>Label,patch=>Patch,number=>Number,module=>Mod);
macro_rules! clear {
    ($($method:ident => $kind:ident),*) => {$(
        #[inline]
        pub(crate) unsafe fn $method(owner:Ptr) {
            unsafe { $kind.clear(owner) }
        }
    )*};
}
clear!(clear_labels=>Label,clear_numbers=>Number,clear_samples=>Samples,clear_modules=>Mod);

/// Return the existing key/value pair for a named IK chain, without
/// constructing a std::string or allocating a missing chain. Table and
/// bucket pointers remain valid only while their skeleton remains pinned.
pub(crate) unsafe fn bone_pair(table: Ptr, name: &[u8]) -> Option<Ptr> {
    unsafe {
        let t = &*table.cast::<Table>();
        let (pos, _, found) = Bone.probe_by(t, hash_bytes(name), |stored| bytes(stored) == name);
        found.then(|| pos.add(Bone.align()))
    }
}
