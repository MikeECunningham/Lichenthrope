// SPDX-License-Identifier: Apache-2.0
//! One complete Zstandard frame per datagram. Determine the output size
//! before growing the destination and reject any non-exact decodes.
use std::cell::RefCell;
use zstd_native::{Compressor, Decompressor};
thread_local! {
    static ENCODER:RefCell<Compressor>=RefCell::new(Compressor::new(1));
    static DECODER:RefCell<Decompressor>=RefCell::new(Decompressor::new());
}

pub(crate) fn encode(src: &[u8], out: &mut [u8], level: i32) -> Option<usize> {
    ENCODER.with_borrow_mut(|encoder| {
        encoder.set_level(level);
        encoder.compress_to_slice(src, out).ok()
    })
}

pub(crate) fn length(src: &[u8], max: usize) -> Option<usize> {
    let len = usize::try_from(zstd_native::content_size(src).ok()??).ok()?;
    (1..=max).contains(&len).then_some(len)
}
pub(crate) fn packet_length(src: &[u8]) -> Option<usize> {
    length(src, super::MAX_BYTES)
}

pub(crate) fn decode(src: &[u8], out: &mut [u8]) -> Option<usize> {
    let expected = length(src, out.len())?;
    DECODER
        .with_borrow_mut(|decoder| decoder.decompress_to_slice(src, &mut out[..expected]).ok())
        .filter(|&n| n == expected)
}
pub(crate) fn pack(src: &[u8], level: i32) -> Option<Vec<u8>> {
    if src.is_empty() {
        return None;
    }
    zstd_native::compress(src, level).ok()
}

/// Reused across a batch of packets. Old script messages may project a
/// 64-bit value directly from the frame, so give them aligned storage.
#[derive(Default)]
pub(crate) struct Batch(Vec<u64>);
impl Batch {
    pub fn unpack(&mut self, src: &[u8]) -> Option<&mut [u8]> {
        let len = packet_length(src)?;
        if len < 3 {
            return None;
        }
        if self.0.len() < len.div_ceil(8) {
            self.0.resize(len.div_ceil(8), 0);
        }
        let data = &mut bytemuck::cast_slice_mut(&mut self.0)[..len];
        DECODER
            .with_borrow_mut(|decoder| decoder.decompress_to_slice(src, data).ok())
            .filter(|&n| n == len)?;
        Some(data)
    }
}

pub(crate) fn unpack(src: &[u8], limit: usize) -> Option<Vec<u8>> {
    let mut dst = vec![0; length(src, limit)?];
    decode(src, &mut dst)?;
    Some(dst)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packet_roundtrip_and_limits() {
        let frame = [
            0x28, 0xb5, 0x2f, 0xfd, 0x20, 0x05, 0x29, 0, 0, b'h', b'e', b'l', b'l', b'o',
        ];
        assert_eq!(unpack(&frame, 5).unwrap(), b"hello");
        assert!(unpack(&frame, 4).is_none());
        assert!(unpack(&frame[..11], 5).is_none());
        for len in [1, 12, 128, 255, 256, 800, 65535, 65536, 262147] {
            let input: Vec<_> = (0..len).map(|i| (i % 128) as u8).collect();
            let mut buf = vec![0; zstd_native::compress_bound(len)];
            let n = encode(&input, &mut buf, 3).unwrap();
            assert_eq!(unpack(&buf[..n], len).unwrap(), input);
            assert!(unpack(&buf[..n - 1], len).is_none());
        }
    }
}
