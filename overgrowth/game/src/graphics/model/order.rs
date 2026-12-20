// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Vertex cache optimization with the same scores and tie breaking as Model.
//! A face outside the 32-entry LRU has only its valence score. Keep those
//! scores for *all* remaining faces in a max tree. Only faces touching the
//! LRU can beat its winner by receiving a cache bonus. The old exhaustive
//! scan scored every face after each insertion, even on disconnected meshes.
#![forbid(unsafe_code)]

const CACHE: usize = 32;

fn cache_scores() -> [f32; CACHE] {
    std::array::from_fn(|i| {
        if i < 3 {
            return 0.75;
        }
        let scale = 1.0 / (CACHE - 3) as f32;
        let value = 1.0 - (i - 3) as f32 * scale;
        libm::pow(f64::from(value), 1.5) as f32
    })
}

fn valence(count: usize) -> f32 {
    if count == 0 {
        return -1.0;
    }
    2.0 * libm::pow(f64::from(count as f32), -0.5) as f32
}

// Positive, finite scores sort by bits. On ties, use the lowest original
// face index just like the first strict '>' in a linear scan. Zero retires a face.
#[derive(Clone, Copy, Default, Eq, PartialEq, Ord, PartialOrd)]
struct Candidate(u64);

impl Candidate {
    fn new(score: f32, face: usize) -> Self {
        debug_assert!(score.is_finite() && score > 0.0);
        Self((u64::from(score.to_bits()) << 32) | u64::from(!(face as u32)))
    }

    fn face(self) -> usize {
        (!(self.0 as u32)) as usize
    }
}

struct Scores(Vec<Candidate>);

impl Scores {
    fn new(n: usize, score: impl Fn(usize) -> f32) -> Self {
        let mut tree = vec![Candidate::default(); n * 2];
        for i in 0..n {
            tree[n + i] = Candidate::new(score(i), i);
        }
        for i in (1..n).rev() {
            tree[i] = tree[2 * i].max(tree[2 * i + 1]);
        }
        Self(tree)
    }

    fn update(&mut self, face: usize, mut score: Candidate) {
        let mut i = self.0.len() / 2 + face;
        while self.0[i] != score {
            self.0[i] = score;
            if i == 1 {
                break;
            }
            score = score.max(self.0[i ^ 1]);
            i /= 2;
        }
    }

    fn best(&self) -> Candidate {
        self.0[1]
    }
}

#[derive(Default, Clone, Copy)]
struct Vertex {
    start: usize,
    count: usize,
    score: f32,
}

impl Vertex {
    fn incident(self) -> std::ops::Range<usize> {
        self.start..self.start + self.count
    }
}

/// Reorder triangles, leaving each winding intact. Validate before changing
/// the caller's index buffer, including on the editor import path.
pub(super) fn triangles(indices: &mut [u32], vertex_count: usize) -> bool {
    let (faces, tail) = indices.as_chunks_mut::<3>();
    if !tail.is_empty() || faces.len() > u32::MAX as usize {
        return false;
    }
    if faces.is_empty() {
        return true;
    }
    let mut vertices = vec![Vertex::default(); vertex_count];
    for &index in faces.iter().flatten() {
        let Some(v) = vertices.get_mut(index as usize) else {
            return false;
        };
        v.count += 1;
    }
    // One contiguous adjacency store, including repeated corners on degenerate faces.
    let mut end = 0;
    let mut max_valence = 0;
    for v in &mut vertices {
        max_valence = max_valence.max(v.count);
        end += v.count;
        v.start = end;
    }
    let mut edges = vec![0; end];
    for (i, face) in faces.iter().enumerate() {
        for &index in face {
            let v = &mut vertices[index as usize];
            v.start -= 1;
            edges[v.start] = i;
        }
    }
    let boost: Vec<_> = (0..=max_valence).map(valence).collect();
    let bonus = cache_scores();
    let base = |i: usize, vertices: &[Vertex]| {
        let [a, b, c] = faces[i].map(|j| boost[vertices[j as usize].count]);
        a + b + c
    };
    let mut scores = Scores::new(faces.len(), |i| base(i, &vertices));
    for v in &mut vertices {
        v.score = boost[v.count];
    }
    let mut lru = Vec::<usize>::with_capacity(CACHE);
    let mut result = Vec::with_capacity(faces.len());
    while result.len() < faces.len() {
        let mut winner = scores.best();
        for &id in &lru {
            for &i in &edges[vertices[id].incident()] {
                let [a, b, c] = faces[i].map(|j| vertices[j as usize].score);
                winner = winner.max(Candidate::new(a + b + c, i));
            }
        }
        let i = winner.face();
        let face = faces[i];
        result.push(face);
        scores.update(i, Candidate::default());
        for &id in &face {
            let id = id as usize;
            let v = &mut vertices[id];
            let incident = &mut edges[v.incident()];
            let pos = incident
                .iter()
                .position(|&n| n == i)
                .expect("incident corner");
            v.count -= 1;
            incident[pos] = incident[v.count];

            if let Some(pos) = lru.iter().position(|&x| x == id) {
                lru.remove(pos);
            } else if lru.len() == CACHE {
                let evicted = &mut vertices[lru.remove(0)];
                evicted.score = boost[evicted.count];
            }
            lru.push(id);
        }
        for (pos, &id) in lru.iter().rev().enumerate() {
            let v = &mut vertices[id];
            v.score = boost[v.count] + bonus[pos];
        }
        // Only the three touched vertices changed valence. Update *after*
        // removing all three corners so no retired face can be put back.
        for id in face {
            for &j in &edges[vertices[id as usize].incident()] {
                scores.update(j, Candidate::new(base(j, &vertices), j));
            }
        }
    }
    faces.copy_from_slice(&result);
    true
}

/// Number vertices by first use and return new-to-original indices for
/// copying the parallel position, UV, normal and skinning streams.
pub(super) fn vertices(indices: &mut [u32], count: usize) -> Option<Vec<i32>> {
    if count > i32::MAX as usize || indices.iter().any(|&id| id as usize >= count) {
        return None;
    }
    let mut map = vec![u32::MAX; count];
    let mut order = Vec::with_capacity(count.min(indices.len()));
    for id in indices {
        let dst = &mut map[*id as usize];
        if *dst == u32::MAX {
            *dst = order.len() as u32;
            order.push(*id as i32);
        }
        *id = *dst;
    }
    Some(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Independent exhaustive selection from the original Model::OptimizeTriangleOrder.
    fn reference(mut faces: Vec<[u32; 3]>, count: usize) -> Vec<u32> {
        let mut degree = vec![0; count];
        let mut recent = Vec::new();
        let mut output = vec![];
        for &v in faces.iter().flatten() {
            degree[v as usize] += 1;
        }
        while !faces.is_empty() {
            let values: Vec<_> = (0..count)
                .map(|i| {
                    let bonus = match recent.iter().position(|&id| id == i) {
                        None => 0.0,
                        Some(0..=2) => 0.75,
                        Some(pos) => {
                            let x = 1.0_f32 - (pos as f32 - 3.0) * (1.0 / 29.0);
                            libm::pow(x as f64, 1.5) as f32
                        }
                    };
                    bonus + 2.0 * libm::pow(degree[i] as f64, -0.5) as f32
                })
                .collect();
            let (mut best, mut value) = (0, 0.0);
            for (i, face) in faces.iter().enumerate() {
                let [a, b, c] = face.map(|j| values[j as usize]);
                if a + b + c > value {
                    best = i;
                    value = a + b + c;
                }
            }
            for id in faces.remove(best) {
                degree[id as usize] -= 1;
                recent.retain(|&n| n != id as usize);
                recent.insert(0, id as usize);
                recent.truncate(32);
                output.push(id);
            }
        }
        output
    }

    #[test]
    fn matches_exhaustive_selection_including_ties_and_cache_eviction() {
        let mut state = 19_u32;
        for (n, max) in [(0, 1), (1, 1), (2, 3), (19, 24), (83, 48), (300, 198)] {
            for _ in 0..5 {
                let faces: Vec<[u32; 3]> = (0..n)
                    .map(|_| {
                        std::array::from_fn(|_| {
                            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                            (state >> 6) % max
                        })
                    })
                    .collect();
                let mut ids = faces.as_flattened().to_vec();
                assert!(triangles(&mut ids, max as usize));
                assert_eq!(ids, reference(faces, max as usize));
            }
        }
    }

    #[test]
    fn vertex_map_discards_unused_and_preserves_first_use() {
        let mut input = [4, 3, 4, 1, 0, 4];
        assert_eq!(vertices(&mut input, 7).unwrap(), [4, 3, 1, 0]);
        assert_eq!(input, [0, 1, 0, 2, 3, 0]);
    }

    #[test]
    fn malformed_input_is_untouched() {
        assert!(!triangles(&mut [1, 2], 3));
        let mut input = [0, 1, 2, 0, 1, u32::MAX];
        let old = input;
        assert!(!triangles(&mut input, 3));
        assert!(vertices(&mut input, 3).is_none());
        assert_eq!(input, old);
    }
}
