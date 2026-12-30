// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Engine text helpers. Byte-oriented config, path and console APIs have
//! intentionally different treatment of embedded NULs and letter case.
use crate::host_abi::{Const, Handle, Text};
use std::ffi::{CStr, c_char};

type C = *const c_char;
#[cfg(not(lich_client))]
unsafe extern "C" {
    fn lich_std_count(v: Const) -> usize;
    fn lich_std_at(v: Const, n: usize) -> *const Text;
    fn lich_std_names(v: Const, pair: bool, n: usize) -> C;
}
unsafe fn bytes<'a>(p: C) -> &'a [u8] {
    if p.is_null() {
        &[]
    } else {
        unsafe { CStr::from_ptr(p) }.to_bytes()
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z10beginswithPKcS0_"))]
pub(crate) unsafe extern "C" fn begins(p: C, q: C) -> bool {
    unsafe { bytes(p).starts_with(bytes(q)) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8endswithPKcS0_"))]
pub(crate) unsafe extern "C" fn ends(p: C, q: C) -> bool {
    unsafe { bytes(p).ends_with(bytes(q)) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8pstrmtchPKcS0_m"))]
pub(crate) unsafe extern "C" fn prefix(p: C, q: C, n: usize) -> bool {
    let (p, q) = unsafe { (bytes(p), bytes(q)) };
    n <= p.len() && n <= q.len() && p[..n] == q[..n]
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z7strcontPKcS0_"))]
pub(crate) unsafe extern "C" fn contains(p: C, q: C) -> bool {
    let (p, q) = unsafe { (bytes(p), bytes(q)) };
    // The legacy helper compares every pattern byte with the SAME
    // candidate. Preserve it for existing script and mod callers.
    !p.is_empty()
        && q.len() <= p.len()
        && p[..(p.len() - q.len() + 1).min(p.len())]
            .iter()
            .any(|c| q.iter().all(|x| x == c))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z12hasBeginningRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES6_"))]
pub(crate) extern "C" fn start(p: &Text, q: &Text) -> bool {
    p.bytes().starts_with(q.bytes())
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z9hasEndingRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES6_"))]
pub(crate) extern "C" fn end(p: &Text, q: &Text) -> bool {
    p.bytes().ends_with(q.bytes())
}
#[cfg(not(lich_client))]
mod arrays {
    use super::*;
    #[unsafe(export_name = "_Z15hasAnyOfEndingsRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKSt6vectorIS4_SaIS4_EE")]
    unsafe extern "C" fn any(p: &Text, q: Const) -> bool {
        let data = p.bytes();
        (0..unsafe { lich_std_count(q) })
            .any(|i| data.ends_with(unsafe { (*lich_std_at(q, i)).bytes() }))
    }
    #[unsafe(export_name = "_Z17FindStringInArrayPPKcmS0_")]
    unsafe extern "C" fn position(p: *const C, len: usize, q: C) -> i32 {
        if p.is_null() {
            return -1;
        }
        let key = unsafe { bytes(q) };
        (0..len)
            .position(|i| unsafe { bytes(*p.add(i)) } == key)
            .map_or(-1, |i| i as i32)
    }
    unsafe fn find(v: Const, q: C, pair: bool) -> i32 {
        let key = unsafe { bytes(q) };
        for n in 0..=i32::MAX {
            let p = unsafe { lich_std_names(v, pair, n as usize) };
            if p.is_null() {
                break;
            }
            if unsafe { bytes(p) } == key {
                return n;
            }
        }
        -1
    }
    #[unsafe(export_name = "_Z17FindStringInArrayRKSt6vectorIPKcSaIS1_EES1_")]
    unsafe extern "C" fn names(v: Const, q: C) -> i32 {
        unsafe { find(v, q, false) }
    }
    #[unsafe(export_name = "_Z17FindStringInArrayRKSt6vectorISt4pairIPKcS2_ESaIS3_EES2_")]
    unsafe extern "C" fn pairs(v: Const, q: C) -> i32 {
        unsafe { find(v, q, true) }
    }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z16UTF8InPlaceLowerPc"))]
unsafe extern "C" fn lowercase(p: *mut c_char) {
    let len = unsafe { bytes(p).len() };
    if len != 0 {
        unsafe { std::slice::from_raw_parts_mut(p.cast::<u8>(), len) }.make_ascii_lowercase();
    }
}
unsafe fn translate(out: *mut u8, capacity: usize, source: C, upper: bool) -> i32 {
    let len = unsafe { bytes(source).len() };
    if !out.is_null() && capacity > 0 {
        let n = len.min(capacity - 1);
        unsafe {
            if n > 0 {
                std::ptr::copy(source.cast(), out, n);
                let s = std::slice::from_raw_parts_mut(out, n);
                if upper {
                    s.make_ascii_uppercase()
                } else {
                    s.make_ascii_lowercase()
                }
            }
            out.add(n).write_bytes(0, capacity - n);
        }
    }
    (len + 1) as i32
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z11UTF8ToLowerPcmPKc"))]
unsafe extern "C" fn lower(out: *mut u8, n: usize, s: C) -> i32 {
    unsafe { translate(out, n, s, false) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z11UTF8ToUpperPcmPKc"))]
pub(crate) unsafe extern "C" fn upper(out: *mut u8, n: usize, s: C) -> i32 {
    unsafe { translate(out, n, s, true) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z11UTF8ToLowerRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"))]
unsafe extern "C" fn lower_text(out: *mut Text, v: &Text) -> *mut Text {
    unsafe { Text::create(out, &v.bytes().to_ascii_lowercase()) }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z18CountCharsInStringPKcc"))]
unsafe extern "C" fn count(p: C, ch: c_char) -> i32 {
    unsafe { bytes(p) }
        .iter()
        .filter(|&&x| x == ch as u8)
        .count() as i32
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z19FindNthCharFromBackPKcci"))]
unsafe extern "C" fn nth(p: C, ch: c_char, n: i32) -> i32 {
    if n <= 0 {
        return -1;
    }
    unsafe { bytes(p) }
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, x)| **x == ch as u8)
        .nth(n as usize - 1)
        .map_or(-1, |(i, _)| i as i32)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8saysTruePKc"))]
pub(crate) unsafe extern "C" fn checkbox(p: C) -> i32 {
    if p.is_null() {
        return -2;
    }
    match unsafe { bytes(p) } {
        b"true" => 1,
        b"false" => 0,
        _ => -1,
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z11nullAsEmptyPKc"))]
pub(crate) extern "C" fn string(p: C) -> C {
    if p.is_null() { c"".as_ptr() } else { p }
}

fn scan(data: &[u8], at: Option<u32>) -> u32 {
    let (mut i, mut n) = (0, 0);
    while i < data.len() {
        if at == Some(n) {
            return i as u32;
        }
        let b = data[i];
        i += 1;
        if b & 0xc0 == 0x80 {
            continue;
        }
        n += 1;
        i += match b {
            0xc0..=0xdf => 1,
            0xe0..=0xef => 2,
            0xf0..=0xf7 => 3,
            _ => 0,
        };
    }
    if at.is_some() { data.len() as u32 } else { n }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z17GetCodepointCountRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"))]
pub(crate) extern "C" fn length(v: &Text) -> u32 {
    scan(v.bytes(), None)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z30GetLengthInBytesForNCodepointsRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEj"))]
pub(crate) extern "C" fn offset(v: &Text, n: u32) -> u32 {
    scan(v.bytes(), Some(n))
}
fn stem(p: &[u8]) -> &[u8] {
    let start = p.iter().rposition(|&c| c == b'/').map_or(0, |i| i + 1);
    match p[start..].iter().position(|&c| c == b'.') {
        Some(i) if i + start > 0 => &p[..i + start],
        _ => p,
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z16RemoveFileEndingNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"))]
pub(crate) unsafe extern "C" fn remove_suffix(out: *mut Text, v: &Text) -> *mut Text {
    unsafe { Text::create(out, stem(v.bytes())) }
}

// TRex::Match requires a complete match for both of these literal
// alternatives. They accept upper case only in the first position.
fn boolean(data: &[u8], positive: bool) -> bool {
    let word = data.split(|&c| c == 0).next().unwrap_or_default();
    if positive {
        matches!(word, b"True" | b"true" | b"Yes" | b"yes")
    } else {
        matches!(word, b"False" | b"false" | b"No" | b"no")
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN11CommonRegexC1Ev"))]
pub(crate) extern "C" fn regex(_mem: Handle) {}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN11CommonRegexC2Ev"))]
extern "C" fn regex_base(mem: Handle) {
    regex(mem)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN11CommonRegex8saysTrueEPKc"))]
pub(crate) unsafe extern "C" fn yes(_mem: Const, s: C) -> bool {
    boolean(unsafe { bytes(s) }, true)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN11CommonRegex8saysTrueERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"))]
extern "C" fn yes_text(_mem: Const, s: &Text) -> bool {
    boolean(s.bytes(), true)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN11CommonRegex9saysFalseEPKc"))]
unsafe extern "C" fn no(_mem: Const, s: C) -> bool {
    boolean(unsafe { bytes(s) }, false)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN11CommonRegex9saysFalseERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"))]
extern "C" fn no_text(_mem: Const, s: &Text) -> bool {
    boolean(s.bytes(), false)
}

#[cfg(lich_client)]
pub use tests::CHECKS;
#[cfg(any(lich_client, test))]
mod tests {
    #[cfg(lich_client)]
    crate::diagnostics::suite!("Strings", legacy_stem, codepoint_offsets,);
    use super::*;
    #[cfg_attr(test, test)]
    fn legacy_stem() {
        assert_eq!(stem(b"./abc/one.mod.xml"), b"./abc/one");
        assert_eq!(stem(b"abc/.cache"), b"abc/");
        assert_eq!(stem(b".hidden"), b".hidden");
    }
    #[cfg_attr(test, test)]
    fn codepoint_offsets() {
        let data = "aé猫🪵".as_bytes();
        assert_eq!(scan(data, None), 4);
        assert_eq!(
            (0..=5).map(|i| scan(data, Some(i))).collect::<Vec<_>>(),
            [0, 1, 3, 6, 10, 10]
        );
        assert_eq!(scan(&[0xe1], Some(1)), 1);
    }
}
