// SPDX-License-Identifier: Apache-2.0
//! One ordered stream of length-prefixed messages per peer. Scene activation
//! can publish thousands of small object records before the I/O task runs.
//! Budget their framed bytes, including the block currently being written.
//! Snapshot traffic has its own independent budget and scheduling priority.
#![forbid(unsafe_code)]
use super::{BUDGET, MAX_PACKET};
use quinn::SendStream;
use std::{collections::VecDeque, io, sync::Mutex};
use tokio::sync::Notify;

const BLOCK: usize = 32 << 10;

#[derive(Default)]
struct Buffers {
    queue: VecDeque<Vec<u8>>,
    pending: usize,
}

#[derive(Default)]
pub(super) struct Control {
    buffers: Mutex<Buffers>,
    ready: Notify,
}

impl Control {
    pub(super) fn pending(&self) -> usize {
        self.buffers.lock().unwrap().pending
    }

    // Never wait for socket progress on the game thread. Small messages
    // share a block, while a large map update gets one exact-size block.
    pub(super) fn push(&self, payload: &[u8]) -> bool {
        debug_assert!((1..=MAX_PACKET).contains(&payload.len()));
        let frame = payload.len() + 4;
        let mut state = self.buffers.lock().unwrap();
        if state.pending + frame > BUDGET {
            return false;
        }
        let notify = state.queue.is_empty();
        if state.queue.back().is_none_or(|v| v.len() + frame > BLOCK) {
            state.queue.push_back(Vec::with_capacity(frame));
        }
        let block = state.queue.back_mut().unwrap();
        if block.capacity() - block.len() < frame {
            // Don't let Vec double the allocation past the block limit.
            let size = (block.capacity() * 2).max(block.len() + frame).min(BLOCK);
            block.reserve_exact(size - block.len());
        }
        block.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        block.extend_from_slice(payload);
        state.pending += frame;
        drop(state);
        if notify {
            self.ready.notify_one();
        }
        true
    }

    fn take(&self) -> Option<Vec<u8>> {
        self.buffers.lock().unwrap().queue.pop_front()
    }

    fn complete(&self, size: usize) {
        self.buffers.lock().unwrap().pending -= size;
    }

    pub(super) async fn send(&self, mut stream: SendStream) -> io::Result<()> {
        // Single consumer. A notification between take() and notified()
        // leaves a permit. No guard can be held across a write or a wait.
        loop {
            let Some(bytes) = self.take() else {
                self.ready.notified().await;
                continue;
            };
            let n = bytes.len();
            let result = stream.write_chunk(bytes.into()).await;
            self.complete(n);
            result?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_stream_counts_in_flight_bytes_and_resumes_within_budget() {
        let lane = Control::default();
        let payload = vec![55u8; MAX_PACKET];
        assert!(lane.push(&payload));
        let sent = lane.take().unwrap();
        assert_eq!(lane.pending(), MAX_PACKET + 4);
        assert!(!lane.push(&payload));
        assert!(lane.push(&payload[8..]));
        assert_eq!(lane.pending(), BUDGET);
        assert!(!lane.push(&[1]));
        lane.complete(sent.len());
        assert!(lane.push(b"resume"));
        let next = lane.take().unwrap();
        assert_eq!(&next[4..], &payload[8..]);
        lane.complete(next.len());
        let last = lane.take().unwrap();
        assert_eq!(last, b"\x00\x00\x00\x06resume");
        lane.complete(last.len());
        assert_eq!(lane.pending(), 0);
    }

    #[test]
    fn many_small_frames_keep_exact_wire_order_across_block_boundaries() {
        let lane = Control::default();
        let mut expected = Vec::new();
        for i in 0u32..20_000 {
            let bytes = i.to_be_bytes();
            expected.extend(4u32.to_be_bytes());
            expected.extend(bytes);
            assert!(lane.push(&bytes));
        }
        let mut actual = Vec::new();
        let mut blocks = 0;
        while let Some(b) = lane.take() {
            assert!(b.len() <= BLOCK);
            actual.extend_from_slice(&b);
            lane.complete(b.len());
            blocks += 1;
        }
        assert_eq!(blocks, expected.len().div_ceil(BLOCK));
        assert_eq!(actual, expected);
        assert_eq!(lane.pending(), 0);
    }
}
