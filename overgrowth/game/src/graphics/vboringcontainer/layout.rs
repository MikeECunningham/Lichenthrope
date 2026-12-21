// SPDX-License-Identifier: Apache-2.0
//! Account for bytes in submission order. Keep monotonic positions through
//! wraparound so a full ring cannot be confused with an empty one. F is a
//! device fence in the renderer and an ordinary number in the tests.
#![forbid(unsafe_code)]
use std::collections::VecDeque;

const START: u32 = 32 << 20;
const TARGET: u32 = 256 << 20;
pub(super) const MAX: u32 = i32::MAX as u32;

pub(super) struct Layout<F> {
    capacity: u32,
    head: u64,
    start: u64,
    pending: VecDeque<(u64, F)>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Action<F> {
    Allocate(u32),
    Grow(u32),
    Wait(F),
    Seal,
}

impl<F> Default for Layout<F> {
    fn default() -> Self {
        Self {
            capacity: 0,
            head: 0,
            start: 0,
            pending: VecDeque::new(),
        }
    }
}

impl<F> Layout<F> {
    /// Detach all references to a buffer that will not be reused.
    pub(super) fn reset(&mut self, capacity: u32) -> impl Iterator<Item = F> + '_ {
        self.capacity = capacity;
        self.head = 0;
        self.start = 0;
        self.pending.drain(..).map(|(_, fence)| fence)
    }

    pub(super) fn seal(&mut self, fence: impl FnOnce() -> F) {
        if self.head != self.start {
            self.pending.push_back((self.start, fence()));
            self.start = self.head;
        }
    }

    /// Wait actions must complete before the next call. No write may
    /// straddle the physical end or reuse bytes protected by a fence.
    pub(super) fn reserve(&mut self, bytes: u32, alignment: u32) -> Action<F> {
        assert!(bytes <= MAX && alignment > 0);
        if self.capacity == 0 {
            return Action::Grow(START.max(bytes));
        }
        let cap = u64::from(self.capacity);
        let count = u64::from(bytes);
        let offset = self.head % cap;
        let aligned = offset.next_multiple_of(u64::from(alignment));
        let mut at = self.head - offset + aligned;
        if aligned + count > cap {
            at = self.head - offset + cap;
        }
        if self.pending.is_empty() && self.start == self.head {
            // Discard gaps and previous laps when the whole ring is free.
            at %= cap;
            self.start = at;
            self.head = at;
        }
        let tail = self.pending.front().map_or(self.start, |&(first, _)| first);
        if at + count - tail <= cap {
            if self.start == self.head {
                // Alignment and wrap gaps contain no data for this fence.
                self.start = at;
            }
            self.head = at + count;
            return Action::Allocate((at % cap) as u32);
        }
        if bytes <= self.capacity
            && let Some((_, fence)) = self.pending.pop_front()
        {
            return Action::Wait(fence);
        }
        if self.capacity >= TARGET && (bytes <= self.capacity / 2 || self.capacity == MAX) {
            return Action::Seal;
        }
        let desired = bytes.saturating_mul(4).min(MAX);
        let mut next = self.capacity.saturating_mul(2).min(MAX);
        while next < desired {
            next = next.saturating_mul(2).min(MAX);
        }
        Action::Grow(next)
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};

    #[test]
    fn exact_fit_wrap_and_pending_frame_cannot_overlap() {
        let mut ring = Layout::default();
        assert_eq!(ring.reserve(16, 20), Grow(START));
        ring.reset(80).for_each(drop);
        assert_eq!(ring.reserve(32, 20), Allocate(0));
        ring.seal(|| 1);
        assert_eq!(ring.reserve(40, 20), Allocate(40));
        ring.seal(|| 2);
        assert_eq!(ring.reserve(20, 20), Wait(1));
        assert_eq!(ring.reserve(20, 20), Allocate(0));
        assert_eq!(ring.reserve(20, 20), Allocate(20));
        assert_eq!(ring.reserve(1, 4), Wait(2));
        assert_eq!(ring.reserve(1, 4), Allocate(40));
        ring.seal(|| 3);
        ring.seal(|| panic!("empty frames need no GPU fence"));
        assert_eq!(ring.reset(0).collect::<Vec<_>>(), [3]);
    }

    #[test]
    fn growth_and_split_at_limit_preserve_whole_reservations() {
        let mut ring = Layout::default();
        ring.reset(128).for_each(drop);
        assert_eq!(ring.reserve(119, 16), Allocate(0));
        assert_eq!(ring.reserve(128, 16), Grow(512));
        ring.reset(TARGET).for_each(drop);
        assert_eq!(ring.reserve(TARGET, 16), Allocate(0));
        assert_eq!(ring.reserve(128, 16), Seal);
        ring.seal(|| 1);
        assert_eq!(ring.reserve(128, 16), Wait(1));
        assert_eq!(ring.reserve(128, 16), Allocate(0));
        assert_eq!(ring.reserve(MAX, 16), Grow(MAX));
    }

    #[test]
    fn mixed_alignment_and_fence_pressure_never_reuse_live_bytes() {
        let mut layout = Layout::default();
        let mut active = Vec::new();
        let mut frame = 1;
        layout.reset(997).for_each(drop);
        for i in 1..=12000 {
            let bytes = 1 + ((i * 173) % 249);
            let alignment = [4, 20, 16, 64, 256][i as usize % 5];
            loop {
                match layout.reserve(bytes, alignment) {
                    Allocate(at) => {
                        assert_eq!(at % alignment, 0);
                        assert!(at + bytes <= layout.capacity);
                        assert!(
                            active
                                .iter()
                                .all(|&(_, lo, hi)| at >= hi || at + bytes <= lo)
                        );
                        active.push((frame, at, at + bytes));
                        break;
                    }
                    Wait(fence) => active.retain(|(tag, _, _)| *tag != fence),
                    Grow(size) => {
                        layout.reset(size).for_each(drop);
                        active.clear();
                    }
                    Seal => unreachable!(),
                }
            }
            if i % 3 == 0 {
                layout.seal(|| frame);
                frame += 1;
            }
        }
    }
}
