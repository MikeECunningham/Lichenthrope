//! Deterministic, bounded A* on the fixed point collision surface. The
//! raster is a derived acceleration structure. Intent (including failed
//! searches and their next retry time) is checkpointed with the bots.
use crate::model::*;
use bevy_ecs::prelude::Resource;
use std::{cmp::Reverse, collections::BinaryHeap};

#[derive(Resource)]
pub struct Surface {
    x: i32,
    z: i32,
    w: i32,
    h: i32,
    // Spans for a column occupy [offsets[cell], offsets[cell+1]). Keep
    // solid-only cells separate from void so gap jumping cannot cross walls.
    offsets: Vec<usize>,
    occupied: Vec<bool>,
    spans: Vec<Span>,
}
#[derive(Clone, Copy)]
struct Span {
    cell: usize,
    floor: i32,
    ceiling: i32,
}
const HEIGHT: i32 = 7 * M / 4;
const STEP: i32 = M / 3;
// A rabbit's sustained jump peaks just under four metres. Reserve
// clearance for the body on the approach, across the void and on landing.
const LEAP: i32 = HEIGHT + 4 * M;
const MAX_GAP: i32 = 8;
const DIR: [(i32, i32); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];
impl Surface {
    pub fn from_map(map: &Arena) -> Self {
        let mut lo = map.spawn(1);
        let mut hi = lo;
        for b in &map.blocks {
            lo.x = lo.x.min(b.min.x);
            lo.z = lo.z.min(b.min.z);
            hi.x = hi.x.max(b.max.x);
            hi.z = hi.z.max(b.max.z);
        }
        let bound = |a: i32, b: i32, c: i32| {
            let min = a.div_euclid(M).max(c.div_euclid(M) - 160);
            let max = b.div_euclid(M).min(c.div_euclid(M) + 160);
            (min, max - min + 1)
        };
        let (x, w) = bound(lo.x, hi.x, map.spawn(1).x);
        let (z, h) = bound(lo.z, hi.z, map.spawn(1).z);
        let mut columns = vec![Vec::<(i32, i32, bool)>::new(); (w * h) as usize];
        for b in &map.blocks {
            let extent = |a: i32, b: i32, k: i32, n: i32| {
                (a.div_euclid(M) - k).max(0)..(b.saturating_sub(1).div_euclid(M) - k + 1).min(n)
            };
            for j in extent(b.min.z, b.max.z, z, h) {
                for i in extent(b.min.x, b.max.x, x, w) {
                    let center = V::new((x + i) * M + M / 2, 0, (z + j) * M + M / 2);
                    // A sub-cell wall can obstruct a route even if it does
                    // not provide enough support to stand on its upper face.
                    columns[(j * w + i) as usize].push((b.min.y, b.max.y, b.under(center)));
                }
            }
        }
        let mut offsets = Vec::with_capacity(columns.len() + 1);
        let mut occupied = Vec::with_capacity(columns.len());
        let mut spans = Vec::new();
        // Union overlapping vertical intervals first. Identical geometry
        // produces identical IDs regardless of the order of input blocks.
        for (cell, mut solid) in columns.into_iter().enumerate() {
            offsets.push(spans.len());
            occupied.push(!solid.is_empty());
            solid.sort_unstable();
            let mut pending: Option<(i32, bool)> = None;
            for (bottom, top, support) in solid {
                if let Some((floor, walkable)) = pending {
                    if bottom <= floor {
                        pending = Some((
                            floor.max(top),
                            walkable && floor >= top || support && top >= floor,
                        ));
                        continue;
                    }
                    if walkable && bottom.saturating_sub(floor) >= HEIGHT {
                        spans.push(Span {
                            cell,
                            floor,
                            ceiling: bottom,
                        });
                    }
                }
                pending = Some((top, support));
            }
            if let Some((floor, true)) = pending {
                spans.push(Span {
                    cell,
                    floor,
                    ceiling: i32::MAX,
                });
            }
        }
        offsets.push(spans.len());
        Self {
            x,
            z,
            w,
            h,
            offsets,
            occupied,
            spans,
        }
    }
    fn index(&self, x: i32, z: i32) -> Option<usize> {
        ((0..self.w).contains(&x) && (0..self.h).contains(&z)).then(|| (z * self.w + x) as usize)
    }
    fn cell(&self, p: V) -> (i32, i32) {
        (p.x.div_euclid(M) - self.x, p.z.div_euclid(M) - self.z)
    }
    fn layers(&self, cell: usize) -> std::ops::Range<usize> {
        self.offsets[cell]..self.offsets[cell + 1]
    }
    fn coords(&self, n: usize) -> (i32, i32) {
        let cell = self.spans[n].cell as i32;
        (cell % self.w, cell / self.w)
    }
    fn pos(&self, n: usize) -> V {
        let (x, z) = self.coords(n);
        V::new(
            (self.x + x) * M + M / 2,
            self.spans[n].floor,
            (self.z + z) * M + M / 2,
        )
    }
    fn support(&self, p: V) -> Option<usize> {
        let (x, z) = self.cell(p);
        self.layers(self.index(x, z)?).find(|&n| {
            let span = self.spans[n];
            span.floor <= p.y.saturating_add(STEP) && p.y.saturating_add(HEIGHT) <= span.ceiling
        })
    }
    fn nearest(&self, p: V) -> Option<usize> {
        let (x, z) = self.cell(p);
        // Resolve exact floor before comparing nearby XZ cells. Otherwise
        // an actor between a bridge and the floor could snap onto the roof.
        if let Some(cell) = self.index(x, z)
            && self.occupied[cell]
        {
            return self
                .support(p)
                .filter(|&n| self.spans[n].floor.abs_diff(p.y) < 6 * M as u32);
        }
        (-2..=2)
            .flat_map(|dz| (-2..=2).filter_map(move |dx| self.index(x + dx, z + dz)))
            .flat_map(|cell| self.layers(cell))
            .filter(|&n| self.spans[n].floor.abs_diff(p.y) < 6 * M as u32)
            .min_by_key(|&n| (self.pos(n) - p).len())
    }
    fn transition(&self, from: usize, to: usize, rise: i32, drop: i32) -> bool {
        let a = self.spans[from];
        let b = self.spans[to];
        let high = a.floor.max(b.floor);
        if b.floor > a.floor.saturating_add(rise)
            || b.floor < a.floor.saturating_sub(drop)
            || high.saturating_add(HEIGHT) > a.ceiling.min(b.ceiling)
        {
            return false;
        }
        let (x, z) = self.coords(from);
        let (u, v) = self.coords(to);
        if x != u && z != v {
            // Forbid squeezing diagonally through the corner of a wall.
            for (i, j) in [(x + (u - x).signum(), z), (x, z + (v - z).signum())] {
                if !self.index(i, j).is_some_and(|cell| {
                    self.layers(cell).any(|n| {
                        let side = self.spans[n];
                        side.floor.abs_diff(a.floor) <= M as u32 / 2
                            && high.saturating_add(HEIGHT) <= side.ceiling
                    })
                }) {
                    return false;
                }
            }
        }
        true
    }
    fn clear(&self, p: V, goal: V) -> bool {
        let (Some(mut prev), Some(end)) = (self.support(p), self.support(goal)) else {
            return false;
        };
        let d = goal - p;
        let steps = d.flat().len() / (M / 2) + 1;
        for k in 1..=steps {
            let (x, z) = self.cell(p + d.scale(k, steps));
            let Some(cell) = self.index(x, z) else {
                return false;
            };
            if self.spans[prev].cell == cell {
                continue;
            }
            let Some(next) = self
                .layers(cell)
                .find(|&j| self.transition(prev, j, STEP, M))
            else {
                return false;
            };
            prev = next;
        }
        prev == end
    }
    // A deep trench with a floor far below is a gap, too. A low roof
    // or a narrow solid slice that supports no walkable layer is a wall.
    fn open_gap(&self, cell: usize, y: i32) -> bool {
        !self.occupied[cell]
            || self.layers(cell).any(|i| {
                let layer = self.spans[i];
                layer.floor < y.saturating_sub(STEP) && layer.ceiling >= y.saturating_add(LEAP)
            })
    }
    // Aim one metre inside the far lip. A single cell without any landing
    // surface behind it cannot safely absorb the horizontal momentum.
    fn landing(&self, source: usize, lip: usize, dx: i32, dz: i32) -> Option<usize> {
        let from = self.spans[source];
        let to = self.spans[lip];
        if from.floor.saturating_add(LEAP) > from.ceiling.min(to.ceiling) {
            return None;
        }
        let (x, z) = self.coords(lip);
        let cell = self.index(x + dx, z + dz)?;
        self.layers(cell).find(|&n| {
            let p = self.spans[n];
            p.floor.abs_diff(to.floor) <= STEP as u32
                && p.ceiling >= from.floor.saturating_add(LEAP)
        })
    }
    fn search(&self, a: &Actor, goal: V) -> Option<(V, bool)> {
        let start = self.nearest(a.pos)?;
        let end = self.nearest(goal)?;
        if start == end {
            return Some((goal, false));
        }
        let mut cost = vec![u32::MAX; self.spans.len()];
        let mut parent = vec![usize::MAX; cost.len()];
        cost[start] = 0;
        let mut work = BinaryHeap::from([Reverse((0u32, 0u32, start))]);
        let reach = if a.race == Race::Rabbit { 3 * M } else { M };
        let mut expanded = 0;
        while let Some(Reverse((_, g, n))) = work.pop() {
            if g != cost[n] {
                continue;
            }
            if n == end {
                let mut dest = n;
                while parent[dest] != start {
                    dest = parent[dest]
                }
                let d = self.pos(dest) - self.pos(start);
                let jump = d.y > M / 3 || d.flat().len() > M * 3 / 2;
                return Some((self.pos(dest), jump));
            }
            expanded += 1;
            if expanded > 4096 {
                break;
            }
            let (x, z) = self.coords(n);
            let y = self.spans[n].floor;
            for (dx, dz) in DIR {
                // Cardinal jumps only. A diagonal can clip the side of a wall.
                // Consider both the immediate step down and leaping over it
                // when the next shelf is too short to brake before a chasm.
                let can_leap = a.race == Race::Rabbit && (dx == 0 || dz == 0);
                for gap in 1..=MAX_GAP + 1 {
                    let Some(cell) = self.index(x + dx * gap, z + dz * gap) else {
                        break;
                    };
                    for lip in self.layers(cell) {
                        if !self.transition(n, lip, reach, 3 * M) {
                            continue;
                        }
                        let j = if gap > 1 {
                            let Some(landing) = self.landing(n, lip, dx, dz) else {
                                continue;
                            };
                            landing
                        } else {
                            lip
                        };
                        let penalty = if gap > 1 || self.spans[j].floor > y.saturating_add(STEP) {
                            60
                        } else {
                            0
                        };
                        let length = gap as u32 + u32::from(gap > 1);
                        let descent = y
                            .saturating_sub(self.spans[j].floor)
                            .saturating_sub(STEP)
                            .max(0) as u32
                            * 16
                            / M as u32;
                        let total = g
                            + penalty
                            + descent
                            + length * if dx == 0 || dz == 0 { 10 } else { 14 };
                        if total < cost[j] {
                            parent[j] = n;
                            cost[j] = total;
                            let h =
                                (self.pos(end) - self.pos(j)).flat().len() as u32 * 10 / M as u32;
                            work.push(Reverse((total + h, total, j)));
                        }
                    }
                    if !can_leap || !self.open_gap(cell, y) {
                        break;
                    }
                }
            }
        }
        None
    }
    pub fn route(&self, s: &State, id: Id, goal: V) -> Route {
        let a = &s.actors[&id];
        if !a.grounded
            && a.jump_held
            && let Some(r) = s.routes.get(&id).filter(|r| r.jump)
        {
            // Once airborne, complete this jump before switching goals.
            // Replanning from the terrain deep below us would steer into a pit.
            return *r;
        }
        if let Some(r) = s.routes.get(&id)
            && (!r.jump || !a.jump_held)
            && r.expires > s.tick
            && (r.goal - goal).len() < M * 2
            && r.via.is_none_or(|v| (v - a.pos).flat().len() > M / 4)
        {
            return *r;
        }
        if self.clear(a.pos, goal) {
            return Route {
                goal,
                via: Some(goal),
                jump: false,
                expires: s.tick + 8,
            };
        }
        let solution = self.search(a, goal);
        Route {
            goal,
            via: solution.map(|r| r.0),
            jump: solution.is_some_and(|r| r.1),
            expires: s.tick
                + if solution.is_some() {
                    30
                } else {
                    60 + rng(s.seed, s.tick, id, 424) % 31
                },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chooses_detour_and_rejects_unreachable() {
        let mut m = Arena::training();
        m.blocks.truncate(1);
        m.blocks.push(Block {
            min: V::new(0, 0, -4 * M),
            max: V::new(M, 9 * M, 4 * M),
        });
        let a = Actor::new(1, true, V::new(-M / 2, 0, M / 2), Race::Rabbit);
        let goal = V::new(2 * M, 0, 0);
        let grid = Surface::from_map(&m);
        assert!(!grid.clear(a.pos, goal));
        let (p, jump) = grid.search(&a, goal).unwrap();
        assert!(!jump && p.x < 0 && p.z != a.pos.z);
        m.blocks[1].min.z = -30 * M;
        m.blocks[1].max.z = 30 * M;
        assert!(Surface::from_map(&m).search(&a, goal).is_none());
    }

    fn room() -> Arena {
        Arena {
            blocks: vec![
                Block {
                    min: V::new(-8 * M, -M, -8 * M),
                    max: V::new(8 * M, 0, 8 * M),
                },
                Block {
                    min: V::new(-8 * M, 2 * M, -8 * M),
                    max: V::new(8 * M, 3 * M, 8 * M),
                },
            ]
            .into(),
            ..Default::default()
        }
    }

    #[test]
    fn same_xz_is_two_routes_and_not_a_vertical_shortcut() {
        let grid = Surface::from_map(&room());
        let p = V::new(-M / 2, 0, M / 2);
        let q = V::new(4 * M, 0, M / 2);
        let up = V::new(0, 3 * M, 0);
        assert!(grid.clear(p, q));
        assert!(grid.clear(p + up, q + up));
        assert!(!grid.clear(p, p + up));
        let mut a = Actor::new(1, true, p, Race::Rabbit);
        assert!(grid.search(&a, p + up).is_none());
        assert_eq!(grid.search(&a, q).unwrap().0.y, 0);
        a.pos = p + up;
        assert!(grid.search(&a, p).is_none());
        assert_eq!(grid.search(&a, q + up).unwrap().0.y, 3 * M);
    }

    #[test]
    fn wall_under_bridge_blocks_only_lower_route_in_any_block_order() {
        let mut m = room();
        m.blocks.push(Block {
            min: V::new(0, 0, -2 * M),
            max: V::new(M, 2 * M, 2 * M),
        });
        let p = V::new(-M / 2, 0, M / 2);
        let q = V::new(2 * M, 0, M / 2);
        let up = V::new(0, 3 * M, 0);
        let a = Actor::new(1, true, p, Race::Rabbit);
        let grid = Surface::from_map(&m);
        assert!(grid.clear(p + up, q + up));
        assert!(!grid.clear(p, q));
        let step = grid.search(&a, q).unwrap();
        assert_eq!(step.0.y, 0);
        assert_eq!(step.0.x, p.x);
        assert!(!step.1);
        m.blocks.reverse();
        assert_eq!(Surface::from_map(&m).search(&a, q), Some(step));
    }

    #[test]
    fn low_headroom_and_thin_walls_are_solid_not_jumpable_void() {
        let mut m = room();
        m.blocks.push(Block {
            min: V::new(0, 3 * M / 2, -8 * M),
            max: V::new(M, 2 * M, 8 * M),
        });
        let p = V::new(-M / 2, 0, M / 2);
        let q = V::new(2 * M, 0, M / 2);
        let a = Actor::new(1, true, p, Race::Rabbit);
        for bottom in [3 * M / 2, 0] {
            m.blocks[2].min.y = bottom;
            m.blocks[2].max.x = M / 6;
            let grid = Surface::from_map(&m);
            assert!(!grid.clear(p, q));
            assert!(grid.search(&a, q).is_none());
        }
    }

    #[test]
    fn approaches_raised_deck_from_open_stair_instead_of_through_ceiling() {
        let mut m = room();
        m.blocks[1] = Block {
            min: V::new(0, 4 * M, -8 * M),
            max: V::new(8 * M, 5 * M, 8 * M),
        };
        m.blocks.push(Block {
            min: V::new(-M, 0, -M),
            max: V::new(0, 5 * M / 2, M),
        });
        let a = Actor::new(1, true, V::new(-3 * M / 2, 0, M / 2), Race::Rabbit);
        let end = V::new(4 * M, 5 * M, M / 2);
        let grid = Surface::from_map(&m);
        let (via, jump) = grid.search(&a, end).unwrap();
        assert!(jump);
        assert_eq!(via, V::new(-M / 2, 5 * M / 2, M / 2));
    }

    #[test]
    fn leap_needs_a_clear_arc_and_room_to_land_above_a_drop() {
        let mut map = Arena::training();
        map.blocks = vec![
            Block {
                min: V::new(-5 * M, -M, -2 * M),
                max: V::new(0, 0, 2 * M),
            },
            Block {
                min: V::new(0, -101 * M, -2 * M),
                max: V::new(10 * M, -100 * M, 2 * M),
            },
            Block {
                min: V::new(6 * M, -M, -2 * M),
                max: V::new(10 * M, 0, 2 * M),
            },
        ]
        .into();
        let mut a = Actor::new(1, true, V::new(-M / 2, 0, M / 2), Race::Rabbit);
        let goal = V::new(9 * M, 0, M / 2);
        let route = |map: &Arena, a: &Actor| Surface::from_map(map).search(a, goal);
        let (via, jump) = route(&map, &a).unwrap();
        assert!(jump && via.x > 7 * M);
        a.race = Race::Dog;
        assert!(route(&map, &a).is_none());
        a.race = Race::Rabbit;
        map.blocks[2].min.x = 9 * M;
        assert!(route(&map, &a).is_none());
        map.blocks[2].min.x = 6 * M;
        map.blocks.push(Block {
            min: V::new(2 * M, 3 * M, -2 * M),
            max: V::new(4 * M, 7 * M, 2 * M),
        });
        assert!(route(&map, &a).is_none());
    }
}
