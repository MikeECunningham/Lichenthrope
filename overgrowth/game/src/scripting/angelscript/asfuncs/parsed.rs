// Copyright Overgrowth Online contributors
// SPDX-License-Identifier: Apache-2.0
//! Character scripts read the same settings many times per frame. Only keep
//! the parsed value while the exact raw bytes of that key still match.
use crate::internal::config::variant::number;
use std::{cell::RefCell, collections::BTreeMap};

#[derive(Default)]
struct Parsed {
    raw: Vec<u8>,
    flag: Option<bool>,
    number: Option<f32>,
}

thread_local! {
    static VALUES: RefCell<BTreeMap<Vec<u8>, Parsed>> = const { RefCell::new(BTreeMap::new()) };
}

fn read<T>(key: &[u8], raw: &[u8], get: impl FnOnce(&mut Parsed) -> T) -> T {
    VALUES.with_borrow_mut(|values| {
        let entry = match values.get_mut(key) {
            Some(cached) => cached,
            None => values.entry(key.to_vec()).or_default(),
        };
        if entry.raw != raw {
            entry.raw.clear();
            entry.raw.extend_from_slice(raw);
            entry.flag = None;
            entry.number = None;
        }
        get(entry)
    })
}

pub(super) fn boolean(key: &[u8], raw: &[u8]) -> bool {
    read(key, raw, |entry| {
        *entry.flag.get_or_insert_with(|| number::integer(raw) == 1)
    })
}
pub(super) fn float(key: &[u8], raw: &[u8]) -> f32 {
    read(key, raw, |entry| {
        *entry.number.get_or_insert_with(|| number::float(raw))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalidate_both_fields_after_either_read() {
        for (text, value, flag) in [
            ("1.25", 1.25, true),
            ("", 0., false),
            ("  1yes", 1., true),
            ("-2.75", -2.75, false),
        ] {
            let raw = text.as_bytes();
            for _ in 0..2 {
                assert_eq!(float(b"x", raw), value);
                assert_eq!(boolean(b"x", raw), flag);
                assert_eq!(boolean(b"x\0", raw), flag);
                assert_eq!(float(b"x\0", raw), value);
            }
        }
    }
}
