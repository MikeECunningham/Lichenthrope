//! Asset checksums from Wolfire's cache and file code (Apache-2.0).
//! MurmurHash3 x86-128 is the original public domain algorithm by
//! Austin Appleby. The engine uses this variant even on x86-64.
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, OsStr, c_char},
    fs::File,
    io::{self, Read},
    slice,
};

#[path = "../game/src/internal/name_hash.rs"]
mod name_hash;
pub(super) use name_hash::djb2;
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
unsafe extern "C" fn lich_name_hash(s: *const c_char) -> u64 {
    djb2(unsafe { CStr::from_ptr(s) }.to_bytes())
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
unsafe extern "C" fn lich_buffer_hash(s: *const u8, n: usize) -> i32 {
    if n == 0 {
        return 5381;
    }
    unsafe { slice::from_raw_parts(s, n) }
        .iter()
        .fold(5381u32, |h, &c| h.wrapping_mul(33).wrapping_add(c as u32)) as i32
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_move_towards(value: f32, target: f32, amount: f32) -> f32 {
    if (value - target).abs() < amount {
        target
    } else if value > target {
        value - amount
    } else {
        value + amount
    }
}

const MULT: [u32; 4] = [0x239b961b, 0xab0e9789, 0x38b34ae5, 0xa1e38b93];
const ADD: [u32; 4] = [0x561ccd1b, 0x0bcaa747, 0x96cd1c35, 0x32ac3b17];
fn absorb(hash: &mut [u32; 4], part: &[u8]) {
    for (i, word) in part.chunks(4).enumerate() {
        let mut bytes = [0; 4];
        bytes[..word.len()].copy_from_slice(word);
        let next = (i + 1) & 3;
        hash[i] ^= u32::from_le_bytes(bytes)
            .wrapping_mul(MULT[i])
            .rotate_left(15 + i as u32)
            .wrapping_mul(MULT[next]);
        if part.len() == 16 {
            hash[i] = hash[i]
                .rotate_left(19 - 2 * i as u32)
                .wrapping_add(hash[next])
                .wrapping_mul(5)
                .wrapping_add(ADD[i]);
        }
    }
}
fn mix(mut h: u32) -> u32 {
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}
fn combine([a, b, c, d]: [u32; 4]) -> [u32; 4] {
    let sum = a.wrapping_add(b).wrapping_add(c).wrapping_add(d);
    [
        sum,
        b.wrapping_add(sum),
        c.wrapping_add(sum),
        d.wrapping_add(sum),
    ]
}

// Fill complete blocks even when a read ends in the middle of a word.
// No single allocation or global engine stack slot proportional to file size.
fn stream(mut input: impl Read, mut visit: impl FnMut(&[u8])) -> io::Result<u64> {
    let mut buf = [0u8; 16384];
    let mut n = 0;
    let mut length = 0;
    loop {
        match input.read(&mut buf[n..]) {
            Ok(0) => {
                visit(&buf[..n]);
                return Ok(length);
            }
            Ok(count) => {
                n += count;
                length += count as u64;
                if n == buf.len() {
                    visit(&buf);
                    n = 0;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => (),
            Err(e) => return Err(e),
        }
    }
}
fn murmur(input: impl Read) -> io::Result<[u64; 2]> {
    let mut h = [1337u32; 4];
    let length = stream(input, |block| {
        for chunk in block.chunks(16) {
            absorb(&mut h, chunk)
        }
    })?;
    if length == 0 {
        return Ok([0; 2]);
    }
    let result = combine(combine(h.map(|x| x ^ length as u32)).map(mix));
    Ok([0, 2].map(|i| result[i] as u64 | (result[i + 1] as u64) << 32))
}
fn checksum(input: impl Read) -> io::Result<u16> {
    let mut total = 0u16;
    stream(input, |buf| {
        for &pair in buf.as_chunks::<2>().0 {
            total = total.wrapping_add(u16::from_le_bytes(pair));
        }
    })?;
    Ok(total)
}

unsafe fn open(path: *const c_char) -> io::Result<File> {
    let bytes = unsafe { CStr::from_ptr(path) }.to_bytes();
    File::open(OsStr::from_bytes(bytes))
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_file_sum(path: *const c_char, out: &mut u16) -> i32 {
    let Ok(file) = (unsafe { open(path) }) else {
        return 1;
    };
    match checksum(file) {
        Ok(value) => {
            *out = value;
            0
        }
        Err(_) => 2,
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_file_hash(path: *const c_char, out: &mut [u64; 2]) {
    *out = unsafe { open(path) }.and_then(murmur).unwrap_or_default();
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_hash_text(words: &[u64; 2], out: &mut [u8; 32]) -> usize {
    let text = format!("{:x}{:x}", words[0], words[1]);
    out[..text.len()].copy_from_slice(text.as_bytes());
    text.len()
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_latest_cache(ptr: *const i64, len: i32) -> i32 {
    if len <= 0 {
        return -1;
    }
    let mut latest = -1;
    let mut best = -1;
    for (i, &date) in unsafe { slice::from_raw_parts(ptr, len as usize) }
        .iter()
        .enumerate()
    {
        if date > latest {
            latest = date;
            best = i as i32;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_first_tie_and_missing() {
        let dates = [-1, 0, 7, 4, 7];
        unsafe {
            assert_eq!(lich_latest_cache(dates.as_ptr(), 1), -1);
            assert_eq!(lich_latest_cache(dates.as_ptr(), 5), 2);
        }
    }
    #[test]
    fn name_and_buffer_byte_rules() {
        let bytes = b"\xff\0a";
        assert_eq!(djb2(bytes), 5381 * 33 - 1);
        assert_eq!(
            unsafe { lich_buffer_hash(bytes.as_ptr(), 3) },
            ((5381 * 33 + 255) * 33) * 33 + 97
        );
    }
    #[test]
    fn file_rules() {
        assert_eq!(checksum(&[255, 255, 2, 0, 77][..]).unwrap(), 1);
        assert_eq!(murmur(&[][..]).unwrap(), [0; 2]);
        let mut s = [0; 32];
        assert_eq!(lich_hash_text(&[0xab, 0x2], &mut s), 3);
        assert_eq!(&s[..3], b"ab2");
    }
    #[test]
    fn odd_short_reads_preserve_carry() {
        struct Split<'a>(&'a [u8]);
        impl Read for Split<'_> {
            fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
                let available = out.len().min(7);
                self.0.read(&mut out[..available])
            }
        }
        let data = (0..50_021).map(|i| i as u8).collect::<Vec<_>>();
        assert_eq!(
            checksum(Split(&data)).unwrap(),
            checksum(data.as_slice()).unwrap()
        );
        assert_eq!(
            murmur(Split(&data)).unwrap(),
            murmur(data.as_slice()).unwrap()
        );
    }
}
