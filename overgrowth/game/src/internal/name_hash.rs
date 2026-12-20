//! Signed-byte name and script hashes, from Overgrowth (Apache-2.0).
pub fn djb2(text: &[u8]) -> u64 {
    // Script and command lookup interpret bytes as signed Linux char.
    text.iter().take_while(|&&c| c != 0).fold(5381u64, |h, &c| {
        h.wrapping_mul(33).wrapping_add_signed(c as i8 as i64)
    })
}
