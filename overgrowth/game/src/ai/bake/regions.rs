//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//
//! Altered Rust port of Recast's region partitioning. The boundary is an
//! ordered ring, not a set. Meeting the same region at two disjoint edges
//! prevents merging. Regions sharing a vertical column cannot merge either.
use super::*;
pub(super) const BORDER: u16 = 0x8000;

#[derive(Default)]
struct Region {
    id: u16,
    size: usize,
    area: u8,
    overlap: bool,
    visited: bool,
    ring: Vec<u16>,
    floors: Vec<u16>,
}
fn collapse(ring: &mut Vec<u16>) {
    ring.dedup();
    if ring.len() > 1 && ring[0] == ring[ring.len() - 1] {
        ring.pop();
    }
}
impl Region {
    fn floor(&mut self, other: u16) {
        if !self.floors.contains(&other) {
            self.floors.push(other);
        }
    }
    fn may_join(&self, other: &Self) -> bool {
        self.area == other.area
            && !self.floors.contains(&other.id)
            && self.ring.iter().filter(|&&id| id == other.id).count() <= 1
    }
    fn replace(&mut self, old: u16, new: u16) {
        if self.id == old {
            self.id = new
        }
        let mut changed = false;
        for neighbor in &mut self.ring {
            if *neighbor == old {
                *neighbor = new;
                changed = true
            }
        }
        if changed {
            collapse(&mut self.ring);
        }
        for floor in &mut self.floors {
            if *floor == old {
                *floor = new
            }
        }
    }
    fn target(&self, all: &[Self], limit: usize) -> Option<u16> {
        if self.id == 0
            || self.size == 0
            || self.overlap
            || (self.size > limit && self.ring.contains(&0))
        {
            return None;
        }
        self.ring
            .iter()
            .copied()
            .filter(|id| id & BORDER == 0)
            .map(|id| &all[usize::from(id)])
            .filter(|other| {
                other.id != 0 && !other.overlap && self.may_join(other) && other.may_join(self)
            })
            .min_by_key(|r| r.size)
            .map(|r| r.id)
            .filter(|&id| id != self.id)
    }
}

fn join(regions: &mut [Region], old: u16, new: u16) -> bool {
    let src = usize::from(old);
    let dst = usize::from(new);
    let a = &regions[dst].ring;
    let b = &regions[src].ring;
    let Some(i) = a.iter().position(|&id| id == old) else {
        return false;
    };
    let Some(j) = b.iter().position(|&id| id == new) else {
        return false;
    };
    let mut ring = Vec::with_capacity(a.len() + b.len() - 2);
    ring.extend_from_slice(&a[i + 1..]);
    ring.extend_from_slice(&a[..i]);
    ring.extend_from_slice(&b[j + 1..]);
    ring.extend_from_slice(&b[..j]);
    collapse(&mut ring);
    regions[dst].ring = ring;
    for k in 0..regions[src].floors.len() {
        let id = regions[src].floors[k];
        regions[dst].floor(id);
    }
    regions[dst].size += regions[src].size;
    regions[src].size = 0;
    regions[src].ring.clear();
    for region in regions {
        if region.id != 0 && region.id & BORDER == 0 {
            region.replace(old, new)
        }
    }
    true
}

fn remove_islands(regions: &mut [Region], min_area: usize) {
    let mut pending = Vec::new();
    let mut visited = Vec::new();
    for i in 1..regions.len() {
        if regions[i].size == 0 || regions[i].visited {
            continue;
        }
        regions[i].visited = true;
        pending.push(i);
        visited.clear();
        let mut count = 0;
        let mut edge = false;
        while let Some(index) = pending.pop() {
            count += regions[index].size;
            visited.push(index);
            for k in 0..regions[index].ring.len() {
                let id = regions[index].ring[k];
                if id & BORDER != 0 {
                    edge = true;
                    continue;
                }
                let next = &mut regions[id as usize];
                if next.id == 0 || next.visited {
                    continue;
                }
                next.visited = true;
                pending.push(id as usize);
            }
        }
        if count < min_area && !edge {
            for &index in &visited {
                regions[index].size = 0;
                regions[index].id = 0;
            }
        }
    }
}

impl Compact {
    fn ring(&self, regions: &[u16], mut c: usize, mut i: usize) -> Vec<u16> {
        let owner = regions[i];
        let label = |col, idx, d| self.adjacent(col, idx, d).map_or(0, |(_, j)| regions[j]);
        let Some(mut dir) = (0..4).find(|&d| label(c, i, d) != owner) else {
            return Vec::new();
        };
        let start = (i, dir);
        let mut ids = Vec::new();
        for _ in 1..40000 {
            let n = label(c, i, dir);
            if n != owner {
                if ids.last() != Some(&n) {
                    ids.push(n);
                }
                dir = (dir + 1) & 3;
            } else if let Some(next) = self.adjacent(c, i, dir) {
                (c, i) = next;
                dir = (dir + 3) & 3;
            } else {
                break;
            }
            if (i, dir) == start {
                break;
            }
        }
        collapse(&mut ids);
        ids
    }

    fn merge(&mut self, ids: &[u16], next: u16, min_area: usize, merge_area: usize) {
        let mut regions: Vec<_> = (0..=next)
            .map(|id| Region {
                id,
                ..Region::default()
            })
            .collect();
        for (c, column) in self.columns.iter().enumerate() {
            for i in column.range() {
                let r = ids[i];
                if r == 0 || r > next {
                    continue;
                }
                let reg = &mut regions[usize::from(r)];
                reg.size += 1;
                for j in column.range() {
                    let same = ids[j];
                    if i == j || same == 0 || same > next {
                        continue;
                    }
                    reg.overlap |= same == r;
                    reg.floor(same);
                }
                if reg.ring.is_empty() {
                    reg.area = self.floors[i].area;
                    reg.ring = self.ring(ids, c, i);
                }
            }
        }
        remove_islands(&mut regions, min_area);
        loop {
            let mut changed = false;
            for i in 1..regions.len() {
                if let Some(target) = regions[i].target(&regions, merge_area) {
                    changed |= join(&mut regions, i as u16, target);
                }
            }
            if !changed {
                break;
            }
        }
        // The reference remaps even unused interior IDs, in order of
        // first occurrence. This includes the next unused sweep ID.
        let mut map = vec![0u16; regions.len()];
        let mut count = 0;
        for reg in &mut regions {
            if reg.id == 0 {
                continue;
            }
            let id = &mut map[reg.id as usize];
            if *id == 0 {
                count += 1;
                *id = count
            }
            reg.id = *id;
        }
        self.max_regions = count;
        for (floor, &id) in self.floors.iter_mut().zip(ids) {
            floor.region = if id & BORDER != 0 {
                id
            } else {
                regions[id as usize].id
            };
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Sweep {
    neighbor: u16,
    contacts: usize,
    id: u16,
}
impl Compact {
    fn initial_regions(&mut self, border: usize) -> (Vec<u16>, u16) {
        let mut ids = vec![0; self.floors.len()];
        self.border = border as i32;
        if border == 0 {
            return (ids, 1);
        }
        let (w, h) = (self.grid.width, self.grid.depth);
        for (c, column) in self.columns.iter().enumerate() {
            let (x, z) = (c % w, c / w);
            // Z strips overwrite X strips at corners.
            let r = if z >= h.saturating_sub(border) {
                4
            } else if z < border {
                3
            } else if x >= w.saturating_sub(border) {
                2
            } else if x < border {
                1
            } else {
                continue;
            };
            for i in column.range() {
                if self.floors[i].area != 0 {
                    ids[i] = BORDER | r;
                }
            }
        }
        (ids, 5)
    }
    pub fn monotone(&mut self, border: usize, min: usize, merge: usize) -> bool {
        let (mut ids, mut next) = self.initial_regions(border);
        let (width, depth) = (self.grid.width, self.grid.depth);
        let mut sweep = Vec::new();
        let mut contacts = Vec::new();
        for z in border..depth.saturating_sub(border) {
            contacts.clear();
            contacts.resize(usize::from(next) + 1, 0usize);
            sweep.clear();
            sweep.push(Sweep::default());
            let columns = z * width + border..z * width + width.saturating_sub(border);
            for c in columns.clone() {
                for i in self.columns[c].range() {
                    let area = self.floors[i].area;
                    if area == 0 {
                        continue;
                    }
                    let neighbor = |d| {
                        self.adjacent(c, i, d)
                            .filter(|&(_, j)| self.floors[j].area == area && ids[j] & BORDER == 0)
                            .map_or(0, |(_, j)| ids[j])
                    };
                    let mut run = usize::from(neighbor(0));
                    if run == 0 {
                        run = sweep.len();
                        if run >= usize::from(BORDER) {
                            return false;
                        }
                        sweep.push(Sweep::default());
                    }
                    let above = neighbor(3);
                    if above != 0 {
                        let current = &mut sweep[run];
                        if current.neighbor == 0 || current.neighbor == above {
                            current.neighbor = above;
                            current.contacts += 1;
                            contacts[usize::from(above)] += 1;
                        } else {
                            current.neighbor = u16::MAX
                        }
                    }
                    ids[i] = run as u16;
                }
            }
            for run in &mut sweep[1..] {
                if run.neighbor != 0
                    && run.neighbor != u16::MAX
                    && contacts[usize::from(run.neighbor)] == run.contacts
                {
                    run.id = run.neighbor;
                } else {
                    if next >= BORDER - 1 {
                        return false;
                    }
                    run.id = next;
                    next += 1;
                }
            }
            for c in columns {
                for i in self.columns[c].range() {
                    if let Some(run) = sweep.get(ids[i] as usize) {
                        ids[i] = run.id;
                    }
                }
            }
        }
        self.merge(&ids, next, min, merge);
        true
    }
}

// Watershed partitions expand in simultaneous passes, then flood the
// remaining cells in their original queue order. Keep the two operations
// distinct. Applying expansions immediately would bias the next cell.
struct Watershed<'a> {
    grid: &'a Compact,
    labels: Vec<u16>,
    steps: Vec<u16>,
    frontier: Vec<(usize, usize)>,
    writes: Vec<(usize, u16, u16)>,
}
impl Watershed<'_> {
    fn expand(&mut self, cells: &[(usize, usize)], level: u16) {
        let mut passes = 0;
        loop {
            self.writes.clear();
            for &(c, i) in cells {
                if self.labels[i] != 0 {
                    continue;
                }
                let mut best = u16::MAX;
                let mut owner = 0;
                for d in 0..4 {
                    let Some((_, j)) = self.grid.adjacent(c, i, d) else {
                        continue;
                    };
                    if self.grid.floors[i].area != self.grid.floors[j].area {
                        continue;
                    }
                    let id = self.labels[j];
                    let distance = self.steps[j].saturating_add(2);
                    if id != 0 && id & BORDER == 0 && distance < best {
                        best = distance;
                        owner = id;
                    }
                }
                if owner != 0 {
                    self.writes.push((i, owner, best))
                }
            }
            if self.writes.is_empty() {
                break;
            }
            for &(i, id, distance) in &self.writes {
                self.labels[i] = id;
                self.steps[i] = distance;
            }
            passes += 1;
            if level != 0 && passes >= 8 {
                break;
            }
        }
    }

    fn conflict(&self, c: usize, i: usize, id: u16) -> bool {
        let area = self.grid.floors[i].area;
        for d in 0..4 {
            let Some((next, j)) = self.grid.adjacent(c, i, d) else {
                continue;
            };
            if self.grid.floors[j].area != area || self.labels[j] & BORDER != 0 {
                continue;
            }
            if self.labels[j] != 0 && self.labels[j] != id {
                return true;
            }
            if let Some((_, k)) = self.grid.adjacent(next, j, d + 1)
                && self.grid.floors[k].area == area
                && self.labels[k] != 0
                && self.labels[k] != id
            {
                return true;
            }
        }
        false
    }

    fn flood(&mut self, start: (usize, usize), level: u16, id: u16) -> bool {
        let area = self.grid.floors[start.1].area;
        let threshold = level.saturating_sub(2);
        let mut assigned = false;
        self.labels[start.1] = id;
        self.steps[start.1] = 0;
        self.frontier.push(start);
        while let Some((c, i)) = self.frontier.pop() {
            if self.conflict(c, i, id) {
                self.labels[i] = 0;
                continue;
            }
            assigned = true;
            for d in 0..4 {
                let Some((column, j)) = self.grid.adjacent(c, i, d) else {
                    continue;
                };
                if self.grid.floors[j].area == area
                    && self.labels[j] == 0
                    && self.grid.distance[j] >= threshold
                {
                    self.labels[j] = id;
                    self.steps[j] = 0;
                    self.frontier.push((column, j));
                }
            }
        }
        assigned
    }
    fn vacant(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.grid
            .columns
            .iter()
            .enumerate()
            .flat_map(|(c, column)| column.range().map(move |i| (c, i)))
            .filter(|&(_, i)| self.grid.floors[i].area != 0 && self.labels[i] == 0)
    }
}
impl Compact {
    pub fn watershed(&mut self, border: usize, min: usize, merge: usize) -> bool {
        if self.distance.len() != self.floors.len() {
            return false;
        }
        let (labels, mut next) = self.initial_regions(border);
        let mut water = Watershed {
            grid: self,
            labels,
            steps: vec![0; self.floors.len()],
            frontier: Vec::new(),
            writes: Vec::new(),
        };
        let mut buckets: [Vec<(usize, usize)>; 8] = std::array::from_fn(|_| Vec::new());
        let mut level = self.max_distance.wrapping_add(1) & !1;
        let mut current = 0;
        while level > 0 {
            level = level.saturating_sub(2);
            if current == 0 {
                for bucket in &mut buckets {
                    bucket.clear()
                }
                for (c, i) in water.vacant() {
                    let index = (level >> 1).saturating_sub(self.distance[i] >> 1) as usize;
                    if let Some(list) = buckets.get_mut(index) {
                        list.push((c, i))
                    }
                }
            } else {
                let (earlier, rest) = buckets.split_at_mut(current);
                rest[0].extend(
                    earlier[current - 1]
                        .iter()
                        .copied()
                        .filter(|&(_, i)| water.labels[i] == 0),
                );
            }
            let cells = &buckets[current];
            water.expand(cells, level);
            for &(c, i) in cells {
                if water.labels[i] == 0 && water.flood((c, i), level, next) {
                    if next >= BORDER - 1 {
                        return false;
                    }
                    next += 1;
                }
            }
            current = (current + 1) & 7;
        }
        let last: Vec<_> = water.vacant().collect();
        water.expand(&last, 0);
        let ids = water.labels;
        self.merge(&ids, next, min, merge);
        true
    }
}
