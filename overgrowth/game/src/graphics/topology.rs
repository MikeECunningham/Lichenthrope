//! Reuse work on identical, undeformed meshes when equipping or spawning a
//! character. A model ID, file name or short asset checksum can be reused
//! after a remount or a live edit. Match every input word, including seams.
use std::collections::VecDeque;

const SLOTS: usize = 16;
const BUDGET: usize = 6 * 1024 * 1024;

struct Entry<const N: usize, T> {
    inputs: [Box<[u32]>; N],
    bytes: usize,
    output: T,
}

pub(crate) struct Cache<const N: usize, T> {
    entries: VecDeque<Entry<N, T>>,
    size: usize,
}
impl<const N: usize, T> Cache<N, T> {
    pub(crate) const fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            size: 0,
        }
    }
    pub(crate) fn get(&mut self, inputs: [&[u32]; N]) -> Option<&T> {
        let index = self.entries.iter().position(|item| {
            item.inputs
                .iter()
                .zip(inputs)
                .all(|(stored, key)| &**stored == key)
        })?;
        // Favor actors still being spawned when switching maps or outfits.
        if index != 0 {
            let hit = self.entries.remove(index)?;
            self.entries.push_front(hit);
        }
        Some(&self.entries.front()?.output)
    }
    pub(crate) fn insert(
        &mut self,
        inputs: [&[u32]; N],
        output_bytes: usize,
        copy: impl FnOnce() -> T,
    ) {
        let bytes = inputs
            .iter()
            .fold(output_bytes, |sum, k| sum.saturating_add(size_of_val(*k)));
        if bytes > BUDGET {
            return;
        }
        while self.size + bytes > BUDGET || self.entries.len() >= SLOTS {
            self.size -= self.entries.pop_back().unwrap().bytes;
        }
        self.entries.push_front(Entry {
            inputs: inputs.map(Box::from),
            bytes,
            output: copy(),
        });
        self.size += bytes;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_spans_and_bounded_history() {
        let mut saved = Cache::new();
        saved.insert([&[1, 2], &[3]], 12, || 7);
        assert_eq!(saved.get([&[1], &[2, 3]]), None);
        assert_eq!(saved.get([&[1, 2], &[4]]), None);
        saved.insert([&[4], &[]], BUDGET, || panic!());
        for i in 0..SLOTS as u32 * 2 {
            assert_eq!(saved.get([&[1, 2], &[3]]), Some(&7));
            saved.insert([&[i], &[]], 4, || i);
        }
        assert!(saved.get([&[0], &[]]).is_none());
        saved.insert([&[44], &[]], BUDGET - 4, || 9);
        assert_eq!(saved.entries.len(), 1);
        assert_eq!(saved.size, BUDGET);
    }
}
