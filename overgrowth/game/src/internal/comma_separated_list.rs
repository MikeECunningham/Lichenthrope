//! Team and objective lists (Internal/comma_separated_list.h).
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use crate::{Ptr, text, view::records::TEXT};

// Empty input has no fields. Leading, adjacent and trailing separators
// still delimit empty fields. Only ordinary spaces are stripped.
pub(crate) fn tokens(list: &[u8]) -> impl Iterator<Item = &[u8]> {
    list.split(|&b| b == b',')
        .filter(move |_| !list.is_empty())
        .map(|raw| {
            let start = raw.iter().position(|&b| b != b' ').unwrap_or(raw.len());
            let end = raw
                .iter()
                .rposition(|&b| b != b' ')
                .map_or(start, |i| i + 1);
            &raw[start..end]
        })
}

pub(crate) unsafe fn append(vector: Ptr, list: &[u8]) {
    for token in tokens(list) {
        unsafe {
            TEXT.construct(vector, |dst| {
                text::from_bytes(dst, token.as_ptr().cast_mut(), token.len() as u64)
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stores_team_names_without_a_second_copy() {
        let mut storage = [0usize; 3];
        let out = storage.as_mut_ptr().cast();
        let input =
            b" , Team One, red   ,,\tgreen,  a very long team name that needs a heap allocation ,";
        let expected: &[&[u8]] = &[
            b"",
            b"Team One",
            b"red",
            b"",
            b"\tgreen",
            b"a very long team name that needs a heap allocation",
            b"",
        ];
        unsafe {
            append(out, b"");
            assert_eq!(storage, [0; 3]);
            append(out, input);
            let first = out.cast::<Ptr>().read();
            assert_eq!(storage[1] - storage[0], expected.len() * 32);
            for (i, value) in expected.iter().enumerate() {
                assert_eq!(text::bytes(first.add(i * 32)), *value);
            }
            TEXT.free(out);
        }
    }
}
