// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Loader and Workshop identities share a signed sentinel. Validity is a pair
//! of independent 64-bit masks, returned upper word first on the host ABI.
use crate::host_abi::{Handle, Text};
unsafe fn emit(out: Handle, data: &[u8], newline: bool) {
    use lichenthrope_game::stream;
    unsafe {
        if !data.is_empty() {
            stream::write_bytes(out.cast(), data);
        }
        if newline {
            stream::end_line(out.cast());
        }
    }
}
unsafe fn lich_std_i32(out: Handle, n: i32) {
    unsafe {
        lichenthrope_game::stream::write_integer(out.cast(), n);
    }
}
unsafe fn lich_std_u64(out: Handle, n: u64) {
    unsafe {
        lichenthrope_game::stream::write_unsigned(out.cast(), n);
    }
}


use lichenthrope_game::ModValidity as Mask;

#[unsafe(export_name = "_ZN11ModValidityC1Ev")]
unsafe extern "C" fn clear(p: *mut Mask) {
    unsafe { p.write(Mask::default()) }
}
#[unsafe(export_name = "_ZN11ModValidityC2Ev")]
unsafe extern "C" fn clear_base(p: *mut Mask) {
    unsafe { clear(p) }
}
#[unsafe(export_name = "_ZN11ModValidityC1Et")]
unsafe extern "C" fn bit(p: *mut Mask, v: u16) {
    unsafe { p.write(Mask::one(v)) }
}
#[unsafe(export_name = "_ZN11ModValidityC2Et")]
unsafe extern "C" fn bit_base(p: *mut Mask, v: u16) {
    unsafe { bit(p, v) }
}
#[unsafe(export_name = "_ZN11ModValidityC1Emm")]
unsafe extern "C" fn both(p: *mut Mask, hi: u64, lo: u64) {
    unsafe { p.write(Mask { hi, lo }) }
}
#[unsafe(export_name = "_ZN11ModValidityC2Emm")]
unsafe extern "C" fn both_base(p: *mut Mask, hi: u64, lo: u64) {
    unsafe { both(p, hi, lo) }
}
#[unsafe(export_name = "_ZNK11ModValidity12IntersectionERKS_")]
extern "C" fn intersection(a: &Mask, b: &Mask) -> Mask {
    a.intersection(*b)
}
#[unsafe(export_name = "_ZNK11ModValidity5UnionERKS_")]
extern "C" fn union(a: &Mask, b: &Mask) -> Mask {
    a.union(*b)
}
#[unsafe(export_name = "_ZN11ModValidity6AppendERKS_")]
unsafe extern "C" fn append(a: *mut Mask, b: *const Mask) -> *mut Mask {
    // operator|= also permits x |= x.
    unsafe {
        a.write((*a).union(*b));
    }
    a
}
#[unsafe(export_name = "_ZN11ModValidityoRERKS_")]
unsafe extern "C" fn or_assign(a: *mut Mask, b: *const Mask) -> *mut Mask {
    unsafe { append(a, b) }
}
#[unsafe(export_name = "_ZNK11ModValiditycoEv")]
extern "C" fn invert(a: &Mask) -> Mask {
    Mask {
        hi: !a.hi,
        lo: !a.lo,
    }
}
#[unsafe(export_name = "_ZNK11ModValidityneERKS_")]
extern "C" fn neq(a: &Mask, b: &Mask) -> bool {
    a != b
}
#[unsafe(export_name = "_ZNK11ModValidity5EmptyEv")]
extern "C" fn empty(a: &Mask) -> bool {
    a.lo | a.hi == 0
}
#[unsafe(export_name = "_ZNK11ModValidity8NotEmptyEv")]
extern "C" fn any(a: &Mask) -> bool {
    !empty(a)
}
#[unsafe(export_name = "_ZNK11ModValidity10IntersectsERKS_")]
extern "C" fn intersects(a: &Mask, b: &Mask) -> bool {
    any(&a.intersection(*b))
}
#[unsafe(export_name = "_ZNK11ModValidityanERKS_")]
extern "C" fn and(a: &Mask, b: &Mask) -> Mask {
    intersection(a, b)
}
#[unsafe(export_name = "_ZNK11ModValidityorERKS_")]
extern "C" fn or(a: &Mask, b: &Mask) -> Mask {
    union(a, b)
}
#[unsafe(export_name = "_ZlsRSoRK11ModValidity")]
unsafe extern "C" fn display_mask(out: Handle, a: &Mask) -> Handle {
    unsafe {
        emit(out, b"ModValidity(", false);
        lich_std_u64(out, a.hi);
        emit(out, b",", false);
        lich_std_u64(out, a.lo);
        emit(out, b")", false);
    }
    out
}

#[repr(C)]
struct Spawner {
    source: Text,
    title: Text,
    path: Text,
    thumbnail: Text,
}

#[unsafe(export_name = "_ZN11SpawnerItemC1Ev")]
unsafe extern "C" fn init_item(p: *mut Text) {
    for i in 0..4 {
        unsafe {
            Text::create(p.add(i), &[]);
        }
    }
}
#[unsafe(export_name = "_ZN11SpawnerItemC2Ev")]
unsafe extern "C" fn init_item_base(p: *mut Text) {
    unsafe { init_item(p) }
}
#[unsafe(export_name = "_ZN11SpawnerItemC1ENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES5_S5_S5_")]
unsafe extern "C" fn item(p: *mut Text, a: &Text, b: &Text, c: &Text, d: &Text) {
    for (i, src) in [a, b, c, d].into_iter().enumerate() {
        unsafe {
            Text::create(p.add(i), src.bytes());
        }
    }
}
#[unsafe(export_name = "_ZN11SpawnerItemC2ENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES5_S5_S5_")]
unsafe extern "C" fn item_base(p: *mut Text, a: &Text, b: &Text, c: &Text, d: &Text) {
    unsafe { item(p, a, b, c, d) }
}
#[unsafe(export_name = "_ZeqRK11SpawnerItemS1_")]
extern "C" fn same(a: &Spawner, b: &Spawner) -> bool {
    a.title.bytes() == b.title.bytes()
        && a.path.bytes() == b.path.bytes()
        && a.thumbnail.bytes() == b.thumbnail.bytes()
}

#[test]
fn bit_masks_have_no_residue() {
    let mut all = Mask::default();
    for i in 0..128 {
        let x = Mask::one(i);
        assert!(!intersects(&x, &all));
        all = all.union(x);
        assert!(intersects(&x, &all));
    }
    assert!(empty(&invert(&all)));
    assert_eq!(Mask::one(128), Mask::default());
}
#[unsafe(export_name = "_ZN5ModIDC1Ev")]
unsafe extern "C" fn module_1_empty(p: *mut i32) {
    unsafe { p.write(-1) }
}
#[unsafe(export_name = "_ZN5ModIDC1Ei")]
unsafe extern "C" fn module_1_id(p: *mut i32, v: i32) {
    unsafe { p.write(v) }
}
#[unsafe(export_name = "_ZN5ModIDC2Ev")]
unsafe extern "C" fn module_2_empty(p: *mut i32) {
    unsafe { p.write(-1) }
}
#[unsafe(export_name = "_ZN5ModIDC2Ei")]
unsafe extern "C" fn module_2_id(p: *mut i32, v: i32) {
    unsafe { p.write(v) }
}
#[unsafe(export_name = "_ZNK5ModID5ValidEv")]
extern "C" fn module_valid(v: &i32) -> bool {
    *v != -1
}
#[unsafe(export_name = "_ZNK5ModIDeqERKS_")]
extern "C" fn module_same(v: &i32, w: &i32) -> bool {
    v == w
}
#[unsafe(export_name = "_ZNK5ModIDneERKS_")]
extern "C" fn module_different(v: &i32, w: &i32) -> bool {
    v != w
}
#[unsafe(export_name = "_ZlsRSoRK5ModID")]
unsafe extern "C" fn module_display(out: Handle, v: &i32) -> Handle {
    unsafe { lich_std_i32(out, *v) };
    out
}
#[unsafe(export_name = "_ZN5UGCIDC1Ev")]
unsafe extern "C" fn ugc_1_empty(p: *mut i32) {
    unsafe { p.write(-1) }
}
#[unsafe(export_name = "_ZN5UGCIDC1Ei")]
unsafe extern "C" fn ugc_1_id(p: *mut i32, v: i32) {
    unsafe { p.write(v) }
}
#[unsafe(export_name = "_ZN5UGCIDC2Ev")]
unsafe extern "C" fn ugc_2_empty(p: *mut i32) {
    unsafe { p.write(-1) }
}
#[unsafe(export_name = "_ZN5UGCIDC2Ei")]
unsafe extern "C" fn ugc_2_id(p: *mut i32, v: i32) {
    unsafe { p.write(v) }
}
#[unsafe(export_name = "_ZN5UGCID5ValidEv")]
extern "C" fn ugc_valid(v: &i32) -> bool {
    *v != -1
}
#[unsafe(export_name = "_ZNK5UGCIDeqERKS_")]
extern "C" fn ugc_same(v: &i32, w: &i32) -> bool {
    v == w
}
#[unsafe(export_name = "_ZNK5UGCIDneERKS_")]
extern "C" fn ugc_different(v: &i32, w: &i32) -> bool {
    v != w
}
#[unsafe(export_name = "_ZlsRSoRK5UGCID")]
unsafe extern "C" fn ugc_display(out: Handle, v: &i32) -> Handle {
    unsafe { lich_std_i32(out, *v) };
    out
}
