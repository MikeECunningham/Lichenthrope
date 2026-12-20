//! Differential test for the gameplay Binn subset, linked to Overdone's
//! original library only by checks/binn.py.
#![allow(dead_code)]
use std::ffi::{CStr, c_char};
use std::ptr::null_mut;
type Raw = *mut u8;
const LIST: i32 = 0xe0;
const OBJECT: i32 = 0xe2;
const BLOB: i32 = 0xc0;
mod fields {
    pub const STRING: i32 = 0xa0;
    pub const BOOL: i32 = 0x80061;
}

#[path = "../src/online/message/wire/bridge.rs"]
mod bridge;
#[path = "../src/online/message/wire/document.rs"]
mod document;

unsafe extern "C" {
    fn binn_object() -> Raw;
    fn binn_list() -> Raw;
    fn binn_free(p: Raw);
    fn binn_ptr(p: Raw) -> Raw;
    fn binn_size(p: Raw) -> i32;
    fn binn_count(p: Raw) -> i32;
    fn binn_list_add(item: Raw, tag: i32, p: *const u8, n: i32) -> i32;
    fn binn_list_get(item: Raw, index: i32, tag: i32, p: Raw, n: *mut i32) -> i32;
    fn binn_object_set(item: Raw, name: *const c_char, tag: i32, p: *const u8, n: i32) -> i32;
    fn binn_object_get(item: Raw, name: *const c_char, tag: i32, p: Raw, n: *mut i32) -> i32;
}

struct Pair(Raw, Raw);
impl Drop for Pair {
    fn drop(&mut self) {
        unsafe {
            binn_free(self.0);
            bridge::binn_free(self.1)
        }
    }
}

impl Pair {
    fn list() -> Self {
        unsafe { Self(binn_list(), bridge::binn_list()) }
    }
    fn object() -> Self {
        unsafe { Self(binn_object(), bridge::binn_object()) }
    }

    fn compare(&self) -> usize {
        unsafe {
            assert_eq!(binn_count(self.0), bridge::binn_count(self.1));
            let n = binn_size(self.0) as usize;
            assert_eq!(n, bridge::binn_size(self.1) as usize);
            let bytes = std::slice::from_raw_parts(binn_ptr(self.0), n);
            assert!(document::valid_packet(bytes));
            let rust = std::slice::from_raw_parts(bridge::binn_ptr(self.1), n);
            if let Some(i) = bytes.iter().zip(rust).position(|(x, y)| x != y) {
                panic!("offset {i} of {n}, C {} Rust {}", bytes[i], rust[i]);
            }
            n
        }
    }
}

const SCALARS: [i32; 11] = [
    0x20,
    0x21,
    0x40,
    0x41,
    0x60,
    0x61,
    0x80,
    0x81,
    0x62,
    0x82,
    fields::BOOL,
];

fn numbers() -> usize {
    let mut samples = vec![
        0,
        1,
        u64::MAX,
        0x7fc0_0021,
        0x8000_0000_0000_0000,
        0x7f80_0000,
    ];
    for bit in [7, 8, 15, 16, 31, 32, 63] {
        for x in (1u64 << bit) - 1..=(1u64 << bit) + 1 {
            samples.extend([x, x.wrapping_neg()]);
        }
    }
    let mut state = 51u64;
    for _ in 0..1024 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        samples.push(state);
    }
    unsafe {
        for bits in &samples {
            let row = Pair::list();
            for &kind in &SCALARS {
                let p = std::ptr::from_ref(bits).cast::<u8>();
                assert_eq!(binn_list_add(row.0, kind, p, 0), 1);
                assert_eq!(bridge::binn_list_add(row.1, kind, p, 0), 1);
            }
            row.compare();
            for pos in 0..=SCALARS.len() as i32 + 1 {
                for tag in SCALARS {
                    let mut a = 0xcccc_cccc_cccc_ccccu64;
                    let mut b = a;
                    let (mut n, mut m) = (-42, -42);
                    let c = binn_list_get(row.0, pos, tag, (&raw mut a).cast(), &mut n);
                    let r = bridge::binn_list_get(row.1, pos, tag, (&raw mut b).cast(), &mut m);
                    assert_eq!(
                        (c, n, a),
                        (r, m, b),
                        "bits={bits:x}, pos={pos}, target={tag:x}"
                    );
                }
            }
        }
    }
    samples.len() * (SCALARS.len() + 2) * SCALARS.len()
}

fn groups() -> usize {
    let mut bytes = 0;
    unsafe {
        let list = Pair::list();
        let data = (0..65536).map(|i| 1 + (i % 251) as u8).collect::<Vec<_>>();
        for n in [
            0, 1, 2, 112, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 190,
            255, 256, 1024, 65536,
        ] {
            let obj = Pair::object();
            for (name, kind) in [(c"Key", fields::STRING), (c"payload", BLOB), (c"kEy", BLOB)] {
                let p = if n == 0 {
                    c"".as_ptr().cast::<u8>()
                } else {
                    data.as_ptr()
                };
                let c = binn_object_set(obj.0, name.as_ptr(), kind, p, n);
                let r = bridge::binn_object_set(obj.1, name.as_ptr(), kind, p, n);
                assert_eq!(c, r);
                bytes += obj.compare();
            }
            for (name, kind) in [(c"key", fields::STRING), (c"PAYLOAD", BLOB)] {
                let mut a: Raw = null_mut();
                let mut b: Raw = null_mut();
                let (mut n1, mut n2) = (0, 0);
                assert_eq!(
                    binn_object_get(obj.0, name.as_ptr(), kind, (&raw mut a).cast(), &mut n1),
                    1
                );
                assert_eq!(
                    bridge::binn_object_get(
                        obj.1,
                        name.as_ptr(),
                        kind,
                        (&raw mut b).cast(),
                        &mut n2
                    ),
                    1
                );
                assert_eq!(n1, n2);
                if n1 > 0 {
                    assert_eq!(
                        std::slice::from_raw_parts(a, n1 as usize),
                        std::slice::from_raw_parts(b, n2 as usize)
                    );
                }
            }
            assert_eq!(
                binn_list_add(list.0, OBJECT, binn_ptr(obj.0), binn_size(obj.0)),
                1
            );
            assert_eq!(
                bridge::binn_list_add(
                    list.1,
                    OBJECT,
                    bridge::binn_ptr(obj.1),
                    bridge::binn_size(obj.1)
                ),
                1
            );
        }
        for _ in 0..110 {
            let x = 1i32;
            assert_eq!(binn_list_add(list.0, 0x61, (&raw const x).cast(), 0), 1);
            assert_eq!(
                bridge::binn_list_add(list.1, 0x61, (&raw const x).cast(), 0),
                1
            );
        }
        bytes += list.compare();
    }
    bytes
}

fn main() {
    println!(
        "{} scalar reads and {} bytes of containers match",
        numbers(),
        groups()
    );
}
