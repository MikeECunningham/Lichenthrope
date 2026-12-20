//! The two whole-field patterns from mod.xml. The caller has already
//! classified missing and oversized text. Keep the byte alphabet independent
//! of the host locale and preserve versions such as "0.41.36-beta".
pub(super) fn id(name: &[u8]) -> bool {
    !name.is_empty() && name.iter().all(|&b| part(b))
}
pub(super) fn version(name: &[u8]) -> bool {
    !name.is_empty() && name.iter().all(|&b| part(b) || b == b'.')
}

fn part(b: u8) -> bool {
    matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allow_only_the_original_character_classes_at_every_position() {
        let alphabet = b"-0123456789abcdefghijklmnopqrstuvwxyz";
        for n in [1, 2, 3, 32, 64] {
            let mut sample = vec![b'a'; n];
            for index in 0..n {
                for byte in 0..=255 {
                    sample[index] = byte;
                    assert_eq!(id(&sample), alphabet.contains(&byte));
                    assert_eq!(version(&sample), byte == b'.' || alphabet.contains(&byte));
                }
                sample[index] = b'z';
            }
        }
        assert!(!id(b"") && !version(b""));
        assert!(id(b"og-online-survival") && version(b"0.41.36-beta"));
    }
}
