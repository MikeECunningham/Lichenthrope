// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Bit layout shared with ModID and the host API. High word first.
#[repr(C)]
#[derive(Copy, Clone, Eq, PartialEq, Default, Debug)]
pub struct ModValidity {
    pub hi: u64,
    pub lo: u64,
}
impl ModValidity {
    pub fn one(bit: u16) -> Self {
        // Always initialize both words. In the native bit constructor one
        // word is ORed into storage which need not have been zeroed.
        match bit {
            0..64 => Self {
                hi: 0,
                lo: 1 << bit,
            },
            64..128 => Self {
                hi: 1 << (bit - 64),
                lo: 0,
            },
            _ => Self::default(),
        }
    }
    pub fn union(self, other: Self) -> Self {
        Self {
            hi: self.hi | other.hi,
            lo: self.lo | other.lo,
        }
    }
    pub fn intersection(self, other: Self) -> Self {
        Self {
            hi: self.hi & other.hi,
            lo: self.lo & other.lo,
        }
    }
    pub fn intersects(self, other: Self) -> bool {
        let both = self.intersection(other);
        both.hi | both.lo != 0
    }
    pub fn without(self, others: Self) -> Self {
        Self {
            hi: self.hi & !others.hi,
            lo: self.lo & !others.lo,
        }
    }
}

#[test]
fn masks_start_clear_in_both_halves_and_ignore_out_of_range_bits() {
    let mut all = ModValidity::default();
    for i in 0..128 {
        let bit = ModValidity::one(i);
        assert!(!all.intersects(bit));
        all = all.union(bit);
        assert!(all.intersects(bit));
        assert!(!all.without(bit).intersects(bit));
    }
    assert_eq!(
        all,
        ModValidity {
            hi: u64::MAX,
            lo: u64::MAX
        }
    );
    assert_eq!(ModValidity::one(128), ModValidity::default());
}
