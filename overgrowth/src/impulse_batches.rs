/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
//! Altered translation of Bullet 2.89 btBatchedConstraints.cpp. A phase
//! consists of independently writable groups, each solved in row order.
//! Never let task scheduling decide where a row lands or how it is reduced.

use super::super::islands::quick_sort;
use super::{Body, Row, V, lich_impulse_random, sub};
use std::{
    array::from_fn,
    ffi::{c_ulong, c_void},
    slice,
};

const PHASES: usize = 8;
const MAX_CHUNKS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub(super) struct Range {
    pub(super) begin: i32,
    pub(super) end: i32,
}

impl Range {
    pub(super) fn span(self) -> std::ops::Range<usize> {
        self.begin as usize..self.end as usize
    }
    pub(super) fn size(self) -> i32 {
        self.end - self.begin
    }
}

type Pair = [usize; 2];

#[derive(Clone, Copy)]
struct Run {
    pair: Pair,
    start: usize,
    count: usize,
}

// Only adjacent rows with identically ordered endpoints collapse. The
// resulting run index seeds the otherwise unconstrained phase bits.
fn runs(pairs: &[Pair]) -> Vec<Run> {
    let mut output = Vec::new();
    let mut start = 0;
    for group in pairs.chunk_by(|a, b| a == b) {
        output.push(Run {
            pair: group[0],
            start,
            count: group.len(),
        });
        start += group.len();
    }
    output
}

type Cell = [usize; 3];
struct Grid {
    chunks: Cell,
    width: usize,
    mask: usize,
    cells: Vec<Option<Cell>>,
}

impl Grid {
    fn new(positions: &[Option<V>], runs: &[Run], flat: bool) -> Option<Self> {
        let mut lower = [1e18_f32; 3];
        let mut upper = [-1e18_f32; 3];
        for &p in positions.iter().flatten() {
            for i in 0..3 {
                if !p[i].is_finite() {
                    return None;
                }
                lower[i] = lower[i].min(p[i]);
                upper[i] = upper[i].max(p[i]);
            }
        }

        // A cell must accommodate the longest dynamic constraint on each
        // axis. An arbitrarily large static floor never affects these bounds.
        let mut size = [0.001_f32; 3];
        for &Run { pair: [a, b], .. } in runs {
            if let (Some(a), Some(b)) = (positions[a], positions[b]) {
                for (limit, delta) in size.iter_mut().zip(sub(b, a)) {
                    *limit = limit.max(delta.abs());
                }
            }
        }
        let extent = sub(upper, lower).map(|d| d.max(1.));
        if !extent.into_iter().all(f32::is_finite) {
            return None;
        }
        // The +1 in Bullet is a double literal following single-precision
        // division. Clamp via Rust casts before sizing the scratch arrays.
        let dimensions =
            |size: V| -> Cell { from_fn(|i| (1.0 + f64::from(extent[i] / size[i])) as usize) };
        let mut mask = PHASES - 1;
        if flat {
            let dim = dimensions(size);
            let axis = (0..3).min_by_key(|&i| dim[i]).unwrap();
            size[axis] = extent[axis] * 2.;
            mask &= !(1 << axis);
        }
        let chunks = loop {
            let candidate = dimensions(size).map(|x| (x / 2).max(1));
            if candidate.into_iter().all(|n| n <= MAX_CHUNKS)
                && candidate.iter().product::<usize>() <= MAX_CHUNKS
            {
                break candidate;
            }
            size = size.map(|x| x * 1.25);
        };
        let width = chunks.iter().product();
        let inverse = size.map(|x| 1. / x);
        let cells = positions
            .iter()
            .map(|p| p.map(|v| from_fn(|i| ((v[i] - lower[i]) * inverse[i]) as usize)))
            .collect();
        Some(Self {
            chunks,
            width,
            mask,
            cells,
        })
    }

    fn batch(&self, index: usize, [a, b]: Pair) -> usize {
        let mut phase = index & self.mask;
        let cell: Cell = match (self.cells[a], self.cells[b]) {
            (Some(a), Some(b)) => from_fn(|i| {
                let low = a[i].min(b[i]);
                if a[i] != b[i] {
                    // A pair spanning a grid boundary must belong to the
                    // color of the lower cell, independent of endpoint order.
                    phase = (phase & !(1 << i)) | (((low & 1) << i) & self.mask);
                }
                low
            }),
            (Some(c), None) | (None, Some(c)) => c,
            (None, None) => [0; 3],
        };
        let [x, y, z]: Cell = from_fn(|i| {
            let offset = (phase >> i) & 1;
            (cell[i].saturating_sub(offset) / 2).min(self.chunks[i] - 1)
        });
        phase * self.width + x + self.chunks[0] * (y + self.chunks[1] * z)
    }
}

// Higher buckets merge into lower buckets, including empty ones. The
// strict upper bound and descending search both affect later solver order.
fn merge(counts: &mut [usize], width: usize, minimum: usize, maximum: usize) -> Vec<usize> {
    let mut target: Vec<_> = (0..counts.len()).collect();
    for i in (0..counts.len()).rev() {
        if counts[i] > 0 && counts[i] < minimum {
            let first = i / width * width;
            if let Some(j) = (first..i).rev().find(|&j| counts[i] + counts[j] < maximum) {
                counts[j] += counts[i];
                counts[i] = 0;
                target[i] = j;
            }
        }
    }
    for i in 0..target.len() {
        target[i] = target[target[i]];
    }
    target
}

#[derive(Default)]
struct Schedule {
    rows: Vec<i32>,
    batches: Vec<Range>,
    phases: Vec<Range>,
}

impl Schedule {
    fn serial(count: i32) -> Self {
        if count == 0 {
            return Self::default();
        }
        Self {
            rows: (0..count).collect(),
            batches: vec![Range {
                begin: 0,
                end: count,
            }],
            phases: vec![Range { begin: 0, end: 1 }],
        }
    }

    fn from_assignments(
        runs: &[Run],
        bucket: &[usize],
        width: usize,
        min: usize,
        max: usize,
    ) -> Self {
        let mut counts = vec![0; PHASES * width];
        for (group, &id) in runs.iter().zip(bucket) {
            counts[id] += group.count;
        }
        let destinations = merge(&mut counts, width, min, max);
        let mut output = Self::default();
        let mut offsets = Vec::with_capacity(counts.len());
        let mut total = 0;
        for phase in counts.chunks_exact(width) {
            let first = output.batches.len();
            for &n in phase {
                offsets.push(total);
                if n > 0 {
                    output.batches.push(Range {
                        begin: total as i32,
                        end: (total + n) as i32,
                    });
                    total += n;
                }
            }
            if first < output.batches.len() {
                output.phases.push(Range {
                    begin: first as i32,
                    end: output.batches.len() as i32,
                });
                quick_sort(&mut output.batches[first..], |a, b| a.size() > b.size());
            }
        }
        output.rows.resize(total, 0);
        for (run, &bucket) in runs.iter().zip(bucket) {
            let cursor = &mut offsets[destinations[bucket]];
            for row in run.start..run.start + run.count {
                output.rows[*cursor] = row as i32;
                *cursor += 1;
            }
        }
        output
    }
}

fn disjoint(
    pairs: &[Pair],
    positions: &[Option<V>],
    rows: &[i32],
    batches: &[Range],
    phases: &[Range],
) -> bool {
    let mut owner = vec![usize::MAX; positions.len()];
    for phase in phases {
        owner.fill(usize::MAX);
        for batch in phase.span() {
            let Some(range) = batches.get(batch) else {
                return false;
            };
            let Some(indices) = rows.get(range.span()) else {
                return false;
            };
            for &row in indices {
                let Some(pair) = pairs.get(row as usize) else {
                    return false;
                };
                for &body in pair {
                    if positions[body].is_some() {
                        if owner[body] != usize::MAX && owner[body] != batch {
                            return false;
                        }
                        owner[body] = batch;
                    }
                }
            }
        }
    }
    true
}

type Writable = extern "C" fn(*const Body) -> bool;
type Parallel = extern "C" fn(i32, *const c_void, unsafe extern "C" fn(*const c_void, i32, i32));
type Emit =
    extern "C" fn(*mut c_void, *const i32, i32, *const Range, i32, *const Range, i32, *const u8);

struct Assignment<'a> {
    grid: &'a Grid,
    runs: &'a [Run],
    output: *mut usize,
}

unsafe extern "C" fn assign(raw: *const c_void, start: i32, end: i32) {
    // Jobs borrow this context for disjoint ranges. The scheduler joins
    // before returning to setup, so row publication never races a worker.
    let task = unsafe { &*raw.cast::<Assignment>() };
    for i in start as usize..end as usize {
        unsafe {
            task.output
                .add(i)
                .write(task.grid.batch(i, task.runs[i].pair))
        };
    }
}

#[repr(C)]
struct Inputs {
    rows: *const Row,
    bodies: *const Body,
    count: i32,
    body_count: i32,
    writable: Writable,
}

impl Inputs {
    unsafe fn gather(&self) -> (Vec<Pair>, Vec<Option<V>>) {
        // Only body IDs are initialized when the contact rows are allocated.
        // Avoid forming any references to their uninitialized kernels.
        let pairs = (0..self.count as usize)
            .map(|i| unsafe { (*self.rows.add(i)).ids.map(|x| x as usize) })
            .collect();
        let positions = (0..self.body_count as usize)
            .map(|i| unsafe {
                let b = self.bodies.add(i);
                (self.writable)(b).then(|| (*b).transform.assume_init_ref().origin.xyz)
            })
            .collect();
        (pairs, positions)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_batches_setup(
    input: &Inputs,
    flat: bool,
    minimum: i32,
    maximum: i32,
    threads: i32,
    parallel: Parallel,
    out: *mut c_void,
    emit: Emit,
) -> bool {
    let min = minimum.max(0) as usize;
    let candidate = (input.count > 0 && (input.count as usize) >= min * 4)
        .then(|| {
            let (pairs, positions) = unsafe { input.gather() };
            let runs = runs(&pairs);
            let grid = Grid::new(&positions, &runs, flat)?;
            let mut buckets = vec![0; runs.len()];
            let job = Assignment {
                grid: &grid,
                runs: &runs,
                output: buckets.as_mut_ptr(),
            };
            parallel(runs.len() as i32, (&raw const job).cast(), assign);
            let plan = Schedule::from_assignments(
                &runs,
                &buckets,
                grid.width,
                min,
                maximum.max(0) as usize,
            );
            disjoint(&pairs, &positions, &plan.rows, &plan.batches, &plan.phases).then_some(plan)
        })
        .flatten();
    let accepted = candidate.is_some();
    let plan = candidate.unwrap_or_else(|| Schedule::serial(input.count));
    let grains: Vec<u8> = plan
        .phases
        .iter()
        .map(|p| (p.size() / 4 / threads.max(1)).max(1) as u8)
        .collect();
    emit(
        out,
        plan.rows.as_ptr(),
        input.count,
        plan.batches.as_ptr(),
        plan.batches.len() as i32,
        plan.phases.as_ptr(),
        plan.phases.len() as i32,
        grains.as_ptr(),
    );
    accepted
}

unsafe fn values<'a, T>(ptr: *const T, count: i32) -> &'a [T] {
    if count == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(ptr, count as usize) }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_batches_validate(
    input: &Inputs,
    rows: *const i32,
    n: i32,
    batches: *const Range,
    b: i32,
    phases: *const Range,
    p: i32,
) -> bool {
    let (pairs, positions) = unsafe { input.gather() };
    unsafe {
        disjoint(
            &pairs,
            &positions,
            values(rows, n),
            values(batches, b),
            values(phases, p),
        )
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_batches_shuffle(
    seed: &mut c_ulong,
    order: *mut i32,
    n: i32,
    rows: *mut i32,
    batches: *const Range,
    b: i32,
) {
    unsafe {
        for i in 1..n as usize {
            let j = lich_impulse_random(seed, i as u32 + 1) as usize;
            std::ptr::swap(order.add(i), order.add(j));
        }
        for range in values(batches, b) {
            // The first row consumes a draw even in a singleton batch.
            let begin = range.begin as usize;
            for i in range.span() {
                let j = begin + lich_impulse_random(seed, (i - begin + 1) as u32) as usize;
                std::ptr::swap(rows.add(i), rows.add(j));
            }
        }
    }
}

use super::super::{
    bullet_array::{Array, method},
    bullet_threads,
    dynamics::bodies::Rigid,
};
use super::{Vector, add, scale};
type Raw = *mut c_void;
#[repr(C)]
#[derive(Default)]
pub(super) struct Batches {
    pub rows: Array<i32>,
    pub batches: Array<Range>,
    pub phases: Array<Range>,
    pub grains: Array<u8>,
    pub order: Array<i32>,
    pub debug: Raw,
}
const _: () = assert!(size_of::<Batches>() == 168);
#[unsafe(export_name = "_ZN20btBatchedConstraints18s_debugDrawBatchesE")]
static DEBUG: crate::physics::tuning::AtomicBool = crate::physics::tuning::AtomicBool::new(false);
extern "C" fn writable(b: *const Body) -> bool {
    unsafe {
        let rb = (*b).original.cast::<Rigid>();
        !rb.is_null() && ((*rb).inv_mass != 0. || (*rb).inv_local.xyz != [0.; 3])
    }
}
unsafe fn inputs(rows: *mut Array<Row>, b: *const Array<Body>) -> Inputs {
    unsafe {
        Inputs {
            rows: (*rows).data,
            bodies: (*b).data,
            count: (*rows).len,
            body_count: (*b).len,
            writable,
        }
    }
}
extern "C" fn schedule(
    n: i32,
    ctx: *const c_void,
    run: unsafe extern "C" fn(*const c_void, i32, i32),
) {
    unsafe { super::solver_for(0, n, 250, ctx, run) }
}
extern "C" fn publish(
    out: Raw,
    rows: *const i32,
    n: i32,
    b: *const Range,
    nb: i32,
    p: *const Range,
    np: i32,
    g: *const u8,
) {
    unsafe {
        let out = out.cast::<Batches>();
        (*out).rows.replace(rows, n);
        (*out).batches.replace(b, nb);
        (*out).phases.replace(p, np);
        (*out).grains.replace(g, np);
        let order = (*out).order.resize_raw(np);
        for i in 0..np as usize {
            order.add(i).write(i as i32)
        }
    }
}
#[unsafe(export_name = "_ZNK20btBatchedConstraints8validateEP20btAlignedObjectArrayI18btSolverConstraintERKS0_I12btSolverBodyE")]
unsafe extern "C" fn validate(
    p: *const Batches,
    r: *mut Array<Row>,
    b: *const Array<Body>,
) -> bool {
    unsafe {
        lich_batches_validate(
            &inputs(r, b),
            (*p).rows.data,
            (*p).rows.len,
            (*p).batches.data,
            (*p).batches.len,
            (*p).phases.data,
            (*p).phases.len,
        )
    }
}
#[unsafe(export_name = "_ZN20btBatchedConstraints5setupEP20btAlignedObjectArrayI18btSolverConstraintERKS0_I12btSolverBodyENS_14BatchingMethodEiiPS0_IcE")]
pub(super) unsafe extern "C" fn setup(
    p: *mut Batches,
    r: *mut Array<Row>,
    b: *const Array<Body>,
    kind: i32,
    minimum: i32,
    maximum: i32,
    _scratch: Raw,
) {
    unsafe {
        let view = inputs(r, b);
        let grid = lich_batches_setup(
            &view,
            kind == 0,
            minimum,
            maximum,
            bullet_threads::thread_count(),
            schedule,
            p.cast(),
            publish,
        );
        if grid && DEBUG.load(crate::physics::tuning::ORDER) && !(*p).debug.is_null() {
            draw(&*p, &view)
        }
    }
}
unsafe fn draw(p: &Batches, input: &Inputs) {
    unsafe {
        let pos = |i: usize| {
            (*input.bodies.add(i))
                .transform
                .assume_init_ref()
                .origin
                .xyz
        };
        let mut low = [1e18f32; 3];
        let mut high = [-1e18f32; 3];
        for i in 0..input.body_count as usize {
            let x = pos(i);
            for j in 0..3 {
                low[j] = low[j].min(x[j]);
                high[j] = high[j].max(x[j])
            }
        }
        let size = scale(sub(high, low), 1.1);
        type Line = extern "C" fn(Raw, &Vector, &Vector, &Vector);
        for i in 0..p.phases.len as usize {
            let phase = *p.phases.data.add(i);
            let last = (p.phases.len - 1) as f32;
            let offset = [0., size[1], size[2] * (i as f32 - last * 0.5)];
            for j in phase.span() {
                let t = (j as i32 - phase.begin) as f32 / (phase.size() - 1).max(1) as f32;
                let color = Vector::from([1. - t, t, i as f32 / last]);
                for k in (*p.batches.data.add(j)).span() {
                    let row = *p.rows.data.add(k);
                    let [a, b] = (*input.rows.add(row as usize))
                        .ids
                        .map(|id| Vector::from(add(pos(id as usize), offset)));
                    method::<Line>(p.debug, 4)(p.debug, &a, &b, &color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merging_does_not_cross_phases_or_fill_to_the_exact_limit() {
        let mut counts = [2, 1, 1, 0, 1, 1];
        assert_eq!(merge(&mut counts, 3, 3, 4), [0, 1, 1, 3, 3, 3]);
        assert_eq!(counts, [2, 2, 0, 2, 0, 0]);
    }

    #[test]
    fn repeated_rows_and_anchored_constraints_keep_stable_phase_numbers() {
        let pairs = [[0, 1], [0, 1], [1, 0], [0, 2], [1, 2]];
        let positions = [Some([0.; 3]), Some([2., 0., 0.]), None];
        let groups = runs(&pairs);
        assert_eq!(groups.len(), 4);
        let grid = Grid::new(&positions, &groups, false).unwrap();
        let buckets: Vec<_> = groups
            .iter()
            .enumerate()
            .map(|(i, r)| grid.batch(i, r.pair))
            .collect();
        let plan = Schedule::from_assignments(&groups, &buckets, grid.width, 1, 6);
        assert_eq!(plan.rows.len(), pairs.len());
        assert_eq!(&plan.rows[..3], &[0, 1, 2]);
        assert!(disjoint(
            &pairs,
            &positions,
            &plan.rows,
            &plan.batches,
            &plan.phases
        ));
    }

    #[test]
    fn dynamic_body_cannot_be_written_by_two_batches_in_one_phase() {
        let pairs = [[0, 1], [0, 2]];
        let batches = [Range { begin: 0, end: 1 }, Range { begin: 1, end: 2 }];
        let phases = [Range { begin: 0, end: 2 }];
        let mut positions = [None, Some([5.; 3]), Some([-5.; 3])];
        assert!(disjoint(&pairs, &positions, &[0, 1], &batches, &phases));
        positions[0] = Some([0.; 3]);
        assert!(!disjoint(&pairs, &positions, &[0, 1], &batches, &phases));
    }
}
