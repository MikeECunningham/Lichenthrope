//! Per-actor state that can change the next decision or animation event
//! without changing today's body poses. The scene owns all pointers until
//! sampling is complete. Only canonical bytes leave this thread.
use crate::Ptr;

#[derive(Default)]
pub struct ActionSamples {
    pool: Vec<Record>,
    active: usize,
    enabled: bool,
}
#[derive(Default)]
struct Record {
    actor: i32,
    motion: Bytes,
    intent: Bytes,
}
#[derive(Default)]
pub(crate) struct Bytes(Vec<u8>);

impl ActionSamples {
    pub fn reset(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.active = 0;
    }
    pub(crate) fn start(&mut self, actor: i32) -> Option<(&mut Bytes, &mut Bytes)> {
        if !self.enabled {
            return None;
        }
        if self.active == self.pool.len() {
            self.pool.push(Record::default());
        }
        let row = &mut self.pool[self.active];
        self.active += 1;
        row.actor = actor;
        row.motion.0.clear();
        row.intent.0.clear();
        Some((&mut row.motion, &mut row.intent))
    }

    pub fn records(&self) -> impl ExactSizeIterator<Item = (i32, &[u8], &[u8])> {
        self.pool[..self.active]
            .iter()
            .map(|row| (row.actor, row.motion.0.as_slice(), row.intent.0.as_slice()))
    }
}

impl Bytes {
    pub(crate) fn number(&mut self, value: u32) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }
    pub(crate) fn byte(&mut self, value: u8) {
        self.0.push(value);
    }
    /// All offsets refer to initialized, padding-free fields. Never read
    /// the containing struct, pointers or padding around native booleans.
    pub(crate) unsafe fn words(&mut self, object: Ptr, fields: &[usize]) {
        for offset in fields {
            self.number(unsafe { object.add(*offset).cast::<u32>().read_unaligned() });
        }
    }
    pub(crate) unsafe fn flags(&mut self, object: Ptr, fields: &[usize]) {
        for offset in fields {
            self.byte(unsafe { *object.add(*offset) });
        }
    }
    pub(crate) unsafe fn string(&mut self, text: Ptr) {
        let data = unsafe { crate::text::bytes(text) };
        self.number(data.len() as u32);
        self.0.extend_from_slice(data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_snapshot_does_not_retain_a_despawned_actor_or_old_layers() {
        let mut samples = ActionSamples::default();
        assert!(samples.start(1).is_none());
        samples.reset(true);
        let (first, _) = samples.start(4).unwrap();
        first.number(1);
        samples.start(7).unwrap().1.number(42);
        assert_eq!(samples.records().len(), 2);
        samples.reset(true);
        let (motion, intent) = samples.start(8).unwrap();
        motion.number(0x04030201);
        intent.byte(5);
        assert_eq!(
            samples.records().collect::<Vec<_>>(),
            [(8, &[1, 2, 3, 4][..], &[5][..])]
        );
        samples.reset(false);
        assert!(samples.start(1).is_none());
        assert_eq!(samples.records().len(), 0);
    }
}
