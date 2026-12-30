//! Reuse complete BLAKE3 subtrees inside the placement stream. Actors
//! precede those bytes and their length can change at any tick. Both
//! edges, all actor state and all rules are always included in full.
#![forbid(unsafe_code)]
use bevy_tasks::TaskPool;
use blake3::{
    Hash, Hasher,
    hazmat::{self, ChainingValue, HasherExt, Mode},
};
use std::ops::Range;

// The length of an actor's action name changes as an attack starts or
// stops. Remember a few offsets so recurring moves don't evict the
// whole landscape. Only bounded metadata and digests live here.
const LAYOUTS: usize = 32;
#[derive(Default)]
pub(super) struct Cache(Vec<(usize, Vec<Band>)>);

struct Band {
    start: usize,
    bytes: Range<usize>,
    // Grouped or untracked maps can use the same parallel pass. They
    // have no revisions and must never hit the cache, even on repeat.
    version: Option<u64>,
    digest: ChainingValue,
    dirty: bool,
}

struct Frame<'a, V> {
    head: &'a mut Hasher,
    map: Range<usize>,
    bytes: &'a [u8],
    game: &'a [u8],
    rules: &'a [u8],
    version: V,
    cache: &'a mut Vec<Band>,
    used: usize,
}

impl Cache {
    pub(super) fn prepare(
        &mut self,
        rows: &super::Measurements,
    ) -> Option<super::PlacementPass<'_>> {
        if rows.placement_bytes().len() < 1024 * 1024 {
            return None;
        }
        let pool = if lichenthrope_game::job::workers() >= 2 {
            bevy_tasks::ComputeTaskPool::try_get().map(|pool| &**pool)
        } else {
            None
        };
        (pool.is_some() || rows.placement_versions().is_some())
            .then_some(super::PlacementPass { cache: self, pool })
    }

    fn layout(&mut self, first: usize) -> &mut Vec<Band> {
        if let Some(i) = self.0.iter().position(|(n, _)| *n == first) {
            self.0[..=i].rotate_right(1);
        } else {
            let mut bands = if self.0.len() == LAYOUTS {
                self.0.pop().unwrap().1
            } else {
                Vec::new()
            };
            bands.clear();
            self.0.insert(0, (first, bands));
        }
        &mut self.0[0].1
    }

    pub(super) fn finish(
        &mut self,
        head: &mut Hasher,
        bytes: &[u8],
        game: &[u8],
        rules: &[u8],
        pool: Option<&TaskPool>,
        version: impl Fn(Range<usize>) -> Option<u64>,
    ) -> Option<Hash> {
        if bytes.len() < 1024 * 1024 {
            return None;
        }
        let first = head.count() as usize;
        let map = first..first + bytes.len();
        let total = map.end + game.len() + rules.len();
        let pivot = hazmat::left_subtree_len(total as u64) as usize;
        // A very large mod payload can put the root split in the middle
        // of the actors or the rules. The ordinary streaming path handles it.
        if pivot < first || pivot > map.end {
            return None;
        }
        let mut f = Frame {
            head,
            map,
            bytes,
            game,
            rules,
            version,
            cache: self.layout(first),
            used: 0,
        };
        // The first use of an action layout can miss the entire landscape.
        // Plan the work using the same tree as the serial reduction. The
        // workers only read immutable bytes and fill disjoint digest slots.
        let dirty = f.prepare(0..pivot) + f.prepare(pivot..total);
        f.cache.truncate(f.used);
        f.used = 0;
        if dirty != 0 {
            if let Some(pool) = pool.filter(|p| p.thread_num() > 1 && dirty >= 512 * 1024) {
                // The recording itself may already be running on this pool.
                // Let the submitting thread fill one chunk. Scope joins
                // the helpers before the serial, ordered reduction.
                let block = f.cache.len().div_ceil(pool.thread_num().min(4));
                let (own, rest) = f.cache.split_at_mut(block);
                pool.scope(|scope| {
                    for group in rest.chunks_mut(block) {
                        scope.spawn(async move { fill(group, bytes) });
                    }
                    fill(own, bytes);
                });
            } else {
                fill(f.cache, bytes);
            }
        }
        let left = f.group(0..pivot);
        let right = f.group(pivot..total);
        debug_assert_eq!(f.cache.len(), f.used);
        Some(hazmat::merge_subtrees_root(&left, &right, Mode::Hash))
    }
}

fn fill(group: &mut [Band], bytes: &[u8]) {
    for band in group.iter_mut().filter(|b| b.dirty) {
        band.digest = Hasher::new()
            .set_input_offset(band.start as u64)
            .update(&bytes[band.bytes.clone()])
            .finalize_non_root();
        band.dirty = false;
    }
}

impl<V: Fn(Range<usize>) -> Option<u64>> Frame<'_, V> {
    fn split(&self, range: &Range<usize>) -> Option<usize> {
        // Keep the two changing edges small. Split only at boundaries
        // supplied by the library for this particular input length.
        let edge = range.start < self.map.start || range.end > self.map.end;
        if range.len() > 128 * 1024 || (edge && range.len() > 16 * 1024) {
            let split = range.start + hazmat::left_subtree_len(range.len() as u64) as usize;
            if (self.map.start..=self.map.end).contains(&split) {
                return Some(split);
            }
        }
        None
    }
    fn prepare(&mut self, range: Range<usize>) -> usize {
        let start = range.start;
        if let Some(split) = self.split(&range) {
            return self.prepare(start..split) + self.prepare(split..range.end);
        }
        if start < self.map.start || range.end > self.map.end {
            return 0;
        }
        let bytes = start - self.map.start..range.end - self.map.start;
        let version = (self.version)(bytes.clone());
        let i = self.used;
        self.used += 1;
        if version.is_some()
            && let Some(old) = self.cache.get(i)
            && old.start == start
            && old.bytes == bytes
            && old.version == version
        {
            return 0;
        }
        let band = Band {
            start,
            bytes,
            version,
            digest: [0; 32],
            dirty: true,
        };
        if i < self.cache.len() {
            self.cache[i] = band;
        } else {
            self.cache.push(band);
        }
        range.len()
    }
    fn group(&mut self, range: Range<usize>) -> ChainingValue {
        let start = range.start;
        if let Some(split) = self.split(&range) {
            let left = self.group(start..split);
            let right = self.group(split..range.end);
            return hazmat::merge_subtrees_non_root(&left, &right, Mode::Hash);
        }
        let edge = start < self.map.start || range.end > self.map.end;
        if edge {
            if start == 0 {
                self.head.update(&self.bytes[..range.end - self.map.start]);
                return self.head.finalize_non_root();
            }
            return Hasher::new()
                .set_input_offset(start as u64)
                .update(&self.bytes[start - self.map.start..])
                .update(self.game)
                .update(self.rules)
                .finalize_non_root();
        }
        let band = &self.cache[self.used];
        self.used += 1;
        debug_assert!(!band.dirty);
        band.digest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn different_actions_share_only_matching_offsets_and_revisions() {
        let mut cache = Cache::default();
        let mut props = vec![0; 1 << 20];
        for (i, len) in [64, 120, 16384, 64, 120, 64].into_iter().enumerate() {
            if i == 4 {
                props[500_811] = 7;
            }
            let mut head = Hasher::new();
            head.update(&vec![i as u8; len]);
            let expected = head.clone().update(&props).update(b"more").finalize();
            let got = cache.finish(&mut head, &props, b"mo", b"re", None, |span| {
                Some(u64::from(i >= 4 && span.contains(&500_811)))
            });
            assert_eq!(got, Some(expected));
        }
        assert_eq!(cache.0.len(), 3);
        for n in 0..LAYOUTS * 2 {
            cache.layout(n);
        }
        assert_eq!(cache.0.len(), LAYOUTS);
    }

    #[test]
    fn unversioned_edits_never_reuse_prior_hashes() {
        let mut data = vec![1; (1 << 20) + 1];
        let pool = bevy_tasks::TaskPoolBuilder::new().num_threads(2).build();
        let mut cache = Cache::default();
        for (value, revision) in [(2, Some(0)), (3, None), (4, None), (5, Some(0))] {
            data[350_101] = value;
            let result = cache.finish(&mut Hasher::new(), &data, &[], &[], Some(&pool), |_| {
                revision
            });
            assert_eq!(result, Some(blake3::hash(&data)));
        }
    }

    #[test]
    fn recording_tasks_can_share_the_pool_when_all_workers_are_busy() {
        use std::sync::Arc;
        let pool = Arc::new(bevy_tasks::TaskPoolBuilder::new().num_threads(2).build());
        let jobs = (1..=4)
            .map(|v| {
                let helpers = Arc::clone(&pool);
                pool.spawn(async move {
                    let bytes = vec![v; 2 << 20];
                    let result = Cache::default().finish(
                        &mut Hasher::new(),
                        &bytes,
                        &[],
                        &[],
                        Some(&helpers),
                        |_| None,
                    );
                    assert_eq!(result, Some(blake3::hash(&bytes)));
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            bevy_tasks::block_on(job);
        }
    }

    #[test]
    fn cached_and_streaming_observations_are_identical() {
        let mut cache = Cache::default();
        let mut data = (0..(3 << 20))
            .map(|i| ((i * 37) ^ (i >> 16)) as u8)
            .collect::<Vec<_>>();
        let mut epoch = [1u64; 192];
        let tail = vec![42; 550000];
        let cases = [
            (0, 1 << 20, 0),
            (1, (1 << 20) + 1, 11),
            (378, 2_097_211, 9),
            (1024, (2 << 20) - 1024, 0),
            (1025, (2 << 20) + 1023, 1),
            (16383, (3 << 20) - 5, 1),
            (16384, 2 << 20, 30732),
            (32769, (1 << 20) + 31, 4307),
            (65534, 2 << 20, 10000),
            (110005, 3 << 20, 510007),
            (1 << 16, 1 << 20, 510233),
            (4, 1 << 20, 12503),
        ];
        let pool = bevy_tasks::TaskPoolBuilder::new().num_threads(3).build();
        let mut generation = 1;
        for (head, len, after) in cases {
            for edit in [None, None, Some(0), Some(len / 2), Some(len - 1)] {
                if let Some(at) = edit {
                    data[at] ^= 0xff;
                    generation += 1;
                    epoch[at / 16384] = generation;
                }
                let (game, rules) = tail[..after].split_at(after / 2);
                let mut h = Hasher::new();
                h.update(&tail[..head]);
                let mut full = h.clone();
                let expected = full
                    .update(&data[..len])
                    .update(game)
                    .update(rules)
                    .finalize();
                let cached = cache
                    .finish(&mut h, &data[..len], game, rules, Some(&pool), |r| {
                        Some(
                            *epoch[r.start / 16384..=(r.end - 1) / 16384]
                                .iter()
                                .max()
                                .unwrap(),
                        )
                    })
                    .unwrap();
                assert_eq!(cached, expected, "head {head}, map {len}, tail {after}");
            }
        }
        let mut h = Hasher::new();
        h.update(&data[..(2 << 20) + 1]);
        let original = h.finalize();
        assert!(
            cache
                .finish(&mut h, &data[..1 << 20], &[], &[], None, |_| Some(0))
                .is_none()
        );
        assert_eq!(h.finalize(), original);
        assert!(
            cache
                .finish(
                    &mut Hasher::new(),
                    &data[..1 << 20],
                    &[],
                    &data,
                    None,
                    |_| Some(0)
                )
                .is_none()
        );
    }
}
